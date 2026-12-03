# CONT1286: native Query preparation and sparse Γ floor

UTC начала 2026-12-03T12:44:21+00:00, cut 2026-12-03T13:04:22.017402+00:00, elapsed 1201s.
Кандидат 1577. Exact early typed metadata floor before owner scan, plus an algebraically single native join sweep when original left input is empty, single prepared query, and historical Γ floor. No new query router or new disk format.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1285 candidate 1569, SHA256 c734ce11dbfe1cdcc2f83bf405879b5d3f064e97965187b51263401a6f16d2ab. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Bitmap-rank invariant: slot i maps to popcount(mask & ((1<<i)-1)); edit toggles exactly one bit and inserts/removes at that rank. Single dense native Value array keeps borrowed nested owners, not one outer Arc per value. Independent 512 sparse transitions and exact original wire. Isolated allocator-probe 64 dense runs: old/new allocations 4,160/64; grows 0/192; requested bytes 278,528/184,320. These are allocator requests, not a latency or all-shapes speed guarantee.
- Путь fresh allocation, открытый полный hot/cold accounting и общий duration критической секции не объявлены доказанными. Only the exact published scope claims common dirty/raw encoded byte admission. #14/#17 остаются открыты; 15/17 ZDM, PASS653 6/7. #16 финальный не запускался.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Additional evidence and red experiments
- Isolated same-native Join: on genuine dormant left and retained right input plus a right deletion, the exact final pairs/FIFO match the immutable old algorithm and an independent 3-pair list. 34→32 actual canonical probes and 12,752→12,464 B requested covered peak for this shape only, not wall time.
- Typed PREPARE metadata owns fixed 61-byte header/checksum and 28 bytes per Physical owner, before opening a frame. Restricted sink checks exact bytes in independent 0/1/4096 cases and refuses one-short with zero payload-owner opens. Real original cold/delta/native proofs separately tracked per candidate.
- Direct explicit 400×400→2 initial cold execution + B1/physical same-budget test original output and wire matched in 1574, but un-dropped durable images retained 3,336 B. No promotion based on that red test. Forward 1578 independently derived 3,272 B for fixed arrays and exposed the remaining 64 B. The forward test now treats the calculated fixed arrays plus the original Arc fund header as distinct owners; no version with a red last-release is selected.
- Some scoped test-only sources were invoked without --lib and the non-test library correctly failed. Those source-registration errors are not claimed as runtime regressions or hidden; exact production registration has the separate check ledger, and scoped --lib runs remain independent.

## Actual scoped execution ledger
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

c1572-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 317.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=353697792 ELAPSED=317.755s EXIT=0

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

c1573-build-scoped-nonlib-failure.log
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
PROCESS_GROUP_RSS_SAMPLED_PEAK=1162043392 ELAPSED=105.680s EXIT=101

c1573-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3251798016 ELAPSED=103.149s EXIT=0

c1573-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.07s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=54042624 ELAPSED=0.430s EXIT=0

c1573-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3356004352 ELAPSED=113.174s EXIT=0

c1573-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 106.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99016704 ELAPSED=106.259s EXIT=0

c1573-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 29.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129654784 ELAPSED=29.070s EXIT=0

c1573-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 115.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146550784 ELAPSED=115.108s EXIT=0

c1573-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 337.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=418295808 ELAPSED=337.261s EXIT=0

c1573-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 9.85s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82849792 ELAPSED=9.889s EXIT=0

c1573-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 20.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79056896 ELAPSED=20.838s EXIT=0

c1573-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2048000 ELAPSED=0.094s EXIT=0

c1573-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1573-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.101s EXIT=0

c1573-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23814144 ELAPSED=0.348s EXIT=0

c1573-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59547648 ELAPSED=0.981s EXIT=0

c1573-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 5.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66670592 ELAPSED=5.474s EXIT=0

c1573-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 5.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66863104 ELAPSED=5.410s EXIT=0

c1573-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 1.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25333760 ELAPSED=1.129s EXIT=0

c1573-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=14233600 ELAPSED=0.088s EXIT=0

c1573-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2904064 ELAPSED=0.093s EXIT=0

c1573-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1573-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80703488 ELAPSED=1.375s EXIT=0

c1573-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 29.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129015808 ELAPSED=29.720s EXIT=0

c1573-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 0.08s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1712996352 ELAPSED=159.020s EXIT=0

c1573-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=501960704 ELAPSED=12.613s EXIT=0

c1573-unit.log
test result: ok. 453 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 144.21s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1345245184 ELAPSED=255.880s EXIT=0

c1574-build-scoped-nonlib-failure.log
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
PROCESS_GROUP_RSS_SAMPLED_PEAK=1151942656 ELAPSED=140.485s EXIT=101

c1574-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3264151552 ELAPSED=107.974s EXIT=0

c1574-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3561607168 ELAPSED=102.028s EXIT=0

c1574-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 131.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98217984 ELAPSED=131.838s EXIT=0

c1574-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 49.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132423680 ELAPSED=49.125s EXIT=0

c1574-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 141.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146067456 ELAPSED=141.595s EXIT=0

c1574-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 349.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416432128 ELAPSED=349.768s EXIT=0

c1574-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 15.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83279872 ELAPSED=15.421s EXIT=0

c1574-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 34.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78811136 ELAPSED=34.261s EXIT=0

c1574-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.085s EXIT=0

c1574-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5357568 ELAPSED=0.090s EXIT=0

c1574-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20254720 ELAPSED=0.105s EXIT=0

c1574-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23261184 ELAPSED=0.342s EXIT=0

c1574-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59383808 ELAPSED=0.580s EXIT=0

c1574-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 7.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67067904 ELAPSED=7.861s EXIT=0

c1574-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 6.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67534848 ELAPSED=7.019s EXIT=0

c1574-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24842240 ELAPSED=0.761s EXIT=0

c1574-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.095s EXIT=0

c1574-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6266880 ELAPSED=0.091s EXIT=0

c1574-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=843776 ELAPSED=0.086s EXIT=0

c1574-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
assertion `left == right` failed
  left: 3336
 right: 0
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=36900864 ELAPSED=0.173s EXIT=101

c1574-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 44.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128245760 ELAPSED=44.913s EXIT=0

c1575-unit-sweep.log
error[E0308]: arguments to this function are incorrect
PROCESS_GROUP_RSS_SAMPLED_PEAK=825819136 ELAPSED=47.669s EXIT=101

c1576-unit-sweep.log
test differential_program::ordered_occurrence1105::cont1575_empty_left_join_sweeps_each_final_pair_once ... CONT1575_NATIVE_JOIN pairs=3 old_probes=34 new_probes=32 old_layout=12752 new_layout=12464 fifo=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 474 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1351680000 ELAPSED=56.714s EXIT=0

c1577-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3268042752 ELAPSED=246.955s EXIT=0

c1577-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 741 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=39628800 ELAPSED=0.162s EXIT=0

c1577-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3060637696 ELAPSED=134.149s EXIT=0

c1577-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 115.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99434496 ELAPSED=115.430s EXIT=0

c1577-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 37.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132308992 ELAPSED=37.507s EXIT=0

c1577-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 127.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146677760 ELAPSED=127.842s EXIT=0

c1577-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 339.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416546816 ELAPSED=339.977s EXIT=0

c1577-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 11.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80838656 ELAPSED=11.984s EXIT=0

c1577-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 25.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79347712 ELAPSED=26.063s EXIT=0

c1577-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8597504 ELAPSED=0.090s EXIT=0

c1577-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4050944 ELAPSED=0.092s EXIT=0

c1577-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3534848 ELAPSED=0.093s EXIT=0

c1577-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22810624 ELAPSED=0.168s EXIT=0

c1577-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=58683392 ELAPSED=0.631s EXIT=0

c1577-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 6.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67448832 ELAPSED=6.084s EXIT=0

c1577-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 4.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68206592 ELAPSED=4.918s EXIT=0

c1577-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24825856 ELAPSED=0.744s EXIT=0

c1577-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1577-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=430080 ELAPSED=0.091s EXIT=0

c1577-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1855488 ELAPSED=0.086s EXIT=0

c1577-delta.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 741 filtered out; finished in 1.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80150528 ELAPSED=1.888s EXIT=0

c1577-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 172 filtered out; finished in 37.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128233472 ELAPSED=37.091s EXIT=0

c1577-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 741 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=52064256 ELAPSED=0.243s EXIT=0

c1577-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=972087296 ELAPSED=68.191s EXIT=0

c1577-unit-roster.log
test wal_payload::cont1577_prepare_fixed_owner_floor_rejects_before_opening_any_image ... CONT1577_PHYSICAL_ROSTER owner_rows=0,1,4096 one_short_zero_opens=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 741 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1708462080 ELAPSED=141.482s EXIT=0

c1577-unit.log
test result: ok. 454 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 133.46s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1353191424 ELAPSED=190.998s EXIT=0

c1578-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3236761600 ELAPSED=234.855s EXIT=0

c1578-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3112984576 ELAPSED=136.485s EXIT=0

c1578-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
assertion `left == right` failed
  left: 3336
 right: 3272
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=101

## Files changed from exact CONT1285
- crates/kernel-durability/src/native_causal_journal/migration_graph1096.rs
- crates/kernel-durability/src/wal_payload.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/runtime_impl/bundle/history_index.rs
- crates/kernel-plan/src/runtime_impl/bundle/revision_build.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/runtime_impl/durable/source_gamma_preflight663.rs
- crates/kernel-plan/src/runtime_impl/owner_types.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-query/src/differential_program/ordered_occurrence1105.rs
- crates/kernel-query/src/lib.rs
