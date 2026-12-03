# CONT1285: native Physical payload/FIFO owners

UTC начала 2026-12-03T12:24:21+00:00, cut 2026-12-03T12:44:21.380975+00:00, elapsed 1200s.
Кандидат 1569. Exact native image identity reuses original header/frame/directory owners; equal bytes from a different owner cannot use this reuse. Admission token is Weak and cannot pin old arrays. Cached Order geometry and prior exact hot/cold native scopes retained.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1284 candidate 1562, SHA256 b5b8af69ca29d40274d6f2af3e0e48000798ca574ff155d92b1f0905fc5b3252. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Bitmap-rank invariant: slot i maps to popcount(mask & ((1<<i)-1)); edit toggles exactly one bit and inserts/removes at that rank. Single dense native Value array keeps borrowed nested owners, not one outer Arc per value. Independent 512 sparse transitions and exact original wire. Isolated allocator-probe 64 dense runs: old/new allocations 4,160/64; grows 0/192; requested bytes 278,528/184,320. These are allocator requests, not a latency or all-shapes speed guarantee.
- Путь fresh allocation, открытый полный hot/cold accounting и общий duration критической секции не объявлены доказанными. Only the exact published scope claims common dirty/raw encoded byte admission. #14/#17 остаются открыты; 15/17 ZDM, PASS653 6/7. #16 финальный не запускался.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Actual scoped execution ledger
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

c1563-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3243831296 ELAPSED=243.102s EXIT=0

c1563-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3217457152 ELAPSED=162.470s EXIT=0

c1563-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 25.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129298432 ELAPSED=25.905s EXIT=0

c1563-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 154.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=142475264 ELAPSED=154.598s EXIT=0

c1563-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 408.96s
PROCESS_GROUP_RSS_SAMPLED_PEAK=355033088 ELAPSED=409.001s EXIT=0

c1563-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 6.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82927616 ELAPSED=6.612s EXIT=0

c1563-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 18.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78766080 ELAPSED=18.758s EXIT=0

c1563-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.086s EXIT=0

c1563-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1563-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.082s EXIT=0

c1563-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23461888 ELAPSED=0.163s EXIT=0

c1563-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=58261504 ELAPSED=0.163s EXIT=0

c1563-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 2.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66846720 ELAPSED=2.487s EXIT=0

c1563-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 3.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67620864 ELAPSED=3.377s EXIT=0

c1563-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25161728 ELAPSED=0.565s EXIT=0

c1563-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1563-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.085s EXIT=0

c1564-unit.log
test result: ok. 453 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 145.93s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1345552384 ELAPSED=258.526s EXIT=0

c1565-check.log
error[E0554]: `#![feature]` may not be used on the stable release channel
PROCESS_GROUP_RSS_SAMPLED_PEAK=2389155840 ELAPSED=117.952s EXIT=101

c1566-build-sigkill.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3230101504 ELAPSED=298.119s EXIT=101

c1566-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3230461952 ELAPSED=102.238s EXIT=0

c1566-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3191574528 ELAPSED=171.258s EXIT=0

c1566-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 20.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=135168000 ELAPSED=20.511s EXIT=0

c1566-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 111.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144826368 ELAPSED=111.097s EXIT=0

c1566-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 342.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416477184 ELAPSED=342.755s EXIT=0

c1566-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83542016 ELAPSED=7.256s EXIT=0

c1566-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 14.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78770176 ELAPSED=14.268s EXIT=0

c1566-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1566-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.084s EXIT=0

c1566-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1566-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23699456 ELAPSED=0.163s EXIT=0

c1566-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59994112 ELAPSED=0.247s EXIT=0

c1566-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67747840 ELAPSED=2.642s EXIT=0

c1566-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67592192 ELAPSED=2.543s EXIT=0

c1566-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25501696 ELAPSED=0.404s EXIT=0

c1566-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1566-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1566-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1567-build-sigkill.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2350002176 ELAPSED=256.218s EXIT=101

c1567-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3250814976 ELAPSED=226.134s EXIT=0

c1567-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=55173120 ELAPSED=0.246s EXIT=0

c1567-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3362603008 ELAPSED=287.537s EXIT=0

c1567-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 139.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99102720 ELAPSED=139.107s EXIT=0

c1567-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 50.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133341184 ELAPSED=50.042s EXIT=0

c1567-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 150.83s
PROCESS_GROUP_RSS_SAMPLED_PEAK=142336000 ELAPSED=150.896s EXIT=0

c1567-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 383.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=353312768 ELAPSED=383.244s EXIT=0

c1567-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 8.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80928768 ELAPSED=8.196s EXIT=0

c1567-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 29.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78635008 ELAPSED=29.796s EXIT=0

c1567-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1567-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1567-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4657152 ELAPSED=0.092s EXIT=0

c1567-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22339584 ELAPSED=0.346s EXIT=0

c1567-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=58994688 ELAPSED=0.408s EXIT=0

c1567-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 2.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66842624 ELAPSED=2.647s EXIT=0

c1567-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 3.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66924544 ELAPSED=3.207s EXIT=0

c1567-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25513984 ELAPSED=0.889s EXIT=0

c1567-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1567-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.088s EXIT=0

c1567-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.78s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80621568 ELAPSED=1.921s EXIT=0

c1567-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 45.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128188416 ELAPSED=45.116s EXIT=0

c1567-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.08s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1697980416 ELAPSED=217.482s EXIT=0

c1567-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=965742592 ELAPSED=87.792s EXIT=0

c1568-check.log
error[E0308]: mismatched types
error[E0277]: a value of type `AllocatedOrdMap1257<SemanticId, RuntimeSupportTimeline1568, _>` cannot be built from an iterator over elements of type `(&kernel_types::SemanticId, RuntimeSupportTimeline1568)`
error[E0277]: a value of type `AllocatedOrdMap1257<SemanticId, RuntimeSupportTimeline1568, _>` cannot be built from an iterator over elements of type `(&kernel_types::SemanticId, RuntimeSupportTimeline1568)`
PROCESS_GROUP_RSS_SAMPLED_PEAK=2407186432 ELAPSED=90.939s EXIT=101

c1569-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3227148288 ELAPSED=264.332s EXIT=0

c1569-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=27492352 ELAPSED=0.201s EXIT=0

c1569-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3472068608 ELAPSED=171.349s EXIT=0

c1569-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 159.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99741696 ELAPSED=159.145s EXIT=0

c1569-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 46.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=134184960 ELAPSED=46.995s EXIT=0

c1569-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 159.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=145051648 ELAPSED=159.800s EXIT=0

c1569-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 412.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417640448 ELAPSED=412.933s EXIT=0

c1569-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82001920 ELAPSED=7.309s EXIT=0

c1569-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 34.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79818752 ELAPSED=34.841s EXIT=0

c1569-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1569-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1569-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1744896 ELAPSED=0.083s EXIT=0

c1569-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24268800 ELAPSED=0.251s EXIT=0

c1569-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=61362176 ELAPSED=0.602s EXIT=0

c1569-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 3.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68288512 ELAPSED=3.299s EXIT=0

c1569-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 3.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69005312 ELAPSED=3.945s EXIT=0

c1569-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=42696704 ELAPSED=1.004s EXIT=0

c1569-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7069696 ELAPSED=0.176s EXIT=0

c1569-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1569-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1569-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.63s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82055168 ELAPSED=1.736s EXIT=0

c1569-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 46.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130891776 ELAPSED=46.052s EXIT=0

c1569-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1708699648 ELAPSED=209.481s EXIT=0

c1569-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=978137088 ELAPSED=74.773s EXIT=0

c1569-unit.log
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 5.30s
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.94s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 453 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 131.93s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 111 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 1.60s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1335476224 ELAPSED=348.708s EXIT=0

c1570-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3233812480 ELAPSED=260.388s EXIT=0

c1570-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3458179072 ELAPSED=245.636s EXIT=0

c1570-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 147.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99106816 ELAPSED=147.339s EXIT=0

c1570-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 48.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131383296 ELAPSED=48.359s EXIT=0

c1570-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 175.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=143261696 ELAPSED=175.167s EXIT=0

c1570-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 400.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=352153600 ELAPSED=400.690s EXIT=0

c1570-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 9.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81477632 ELAPSED=9.083s EXIT=0

c1570-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 33.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78721024 ELAPSED=33.175s EXIT=0

c1570-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.102s EXIT=0

c1570-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1570-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1570-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23568384 ELAPSED=0.223s EXIT=0

c1570-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59039744 ELAPSED=0.244s EXIT=0

c1570-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 4.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67190784 ELAPSED=5.023s EXIT=0

c1570-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 3.63s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67813376 ELAPSED=3.658s EXIT=0

c1570-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25456640 ELAPSED=0.486s EXIT=0

c1570-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1570-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.086s EXIT=0

c1570-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 171 filtered out; finished in 46.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128479232 ELAPSED=46.327s EXIT=0

c1571-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3372544000 ELAPSED=170.446s EXIT=0

c1572-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3261440000 ELAPSED=258.293s EXIT=0

c1572-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3427209216 ELAPSED=272.150s EXIT=0

c1572-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 106.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98926592 ELAPSED=106.933s EXIT=0

c1572-cont1236_integrated.log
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
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 25.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130031616 ELAPSED=25.909s EXIT=0

c1572-cont1242_unordered_tree_rolling_n4096.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
CONT1546_SPARSE_LINEAGE checked=0 rewritten=5 roster=5
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 122.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=143953920 ELAPSED=122.891s EXIT=0

c1572-cont1251_building_exact_single_flight_matrix.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 7.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83664896 ELAPSED=7.105s EXIT=0

c1572-cont1273_mixed_query_history_rolling.log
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 17.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78327808 ELAPSED=18.071s EXIT=0

c1572-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.082s EXIT=0

c1572-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1572-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.083s EXIT=0

c1572-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23314432 ELAPSED=0.163s EXIT=0

c1572-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59215872 ELAPSED=0.243s EXIT=0

c1572-cont1521_residual_target_keeps.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=41
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 2.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67461120 ELAPSED=2.691s EXIT=0

c1572-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1546_SPARSE_LINEAGE checked=3 rewritten=1 roster=41
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 3.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67567616 ELAPSED=3.222s EXIT=0

c1572-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25460736 ELAPSED=0.491s EXIT=0

c1572-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1572-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1572-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.082s EXIT=0

c1572-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 23.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128413696 ELAPSED=23.999s EXIT=0

## Files changed from exact CONT1284
- crates/kernel-durability/src/descriptor/physical_image1032.rs
- crates/kernel-durability/src/native_causal_journal/migration_graph1096.rs
- crates/kernel-persistent/src/physical_page_directory121.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/native_storage/direct_physical_checkpoint_codec177.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
