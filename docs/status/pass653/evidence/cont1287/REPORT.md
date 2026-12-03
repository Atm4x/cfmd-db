# CONT1287: source-shaped overlap and exact archive ownership

UTC начала 2026-12-03T13:04:21+00:00, cut 2026-12-03T13:24:21.713204+00:00, elapsed 1200s.
Кандидат 1586. Detached fd fsync applies only to optimistic online reservation with no held writer turn. Existing prepare/stale authority is rejoined; strict and fenced final sync remains. Shared lower typed roster and finalized 3,272 B+64 B archive ownership. Scoped closure only, 15/17.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1286 candidate 1577, SHA256 3325d5f1d7557d2b6eabf09304cc699c4f480919380a117c48c6b4ce2be5cf0e. Rust 1.100.0.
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

## Forward candidate evidence, not a closure claim
- Exact native prepared-image metadata comparison uses one pinned relational roster and verifies every decoded owner id, next occurrence slot and image length before taking the original immutable Arc; cold recovery still builds and verifies independent owners. The residual registry still builds the original first roster, with mandatory fixed-width metadata admitted before the scan.
- Exact off-turn sync applies only to optimistic online reservation and only the identical old inode; the authority is verified again under a fresh writer turn before permitting PREPARE. Three writer-overlap/rebase/cold-compaction cases and three wrong-reservation/stale/exact-I/O-error cases only prove this scope. Strict/fenced and publication fsync, plus the conditional bound for OS storage scheduling, remain outside.
- Forward Global work: independently reproduced old map-page refund into wrong cut; observed classes/role arrays/limbs now have distinct retained owners. c1596 focused six cases: 100-bit accumulator, 2,000-bit signed cancellation, last drop, exact 16,384 bytes for one comparator over two separate 8 KiB texts, native N4096 weighted sum and old multiway/tree oracles. Full original runtime/owner suite is separate and not attributed to this checkpoint.

## Actual scoped execution ledger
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

c1579-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2399113216 ELAPSED=84.615s EXIT=101

c1580-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0596]: cannot borrow data in an `Arc` as mutable
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3435585536 ELAPSED=103.551s EXIT=101

c1581-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
error[E0596]: cannot borrow data in an `Arc` as mutable
PROCESS_GROUP_RSS_SAMPLED_PEAK=3234308096 ELAPSED=117.884s EXIT=101

c1582-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3250663424 ELAPSED=113.676s EXIT=0

c1582-unit-roster-cli-failure.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=1

c1582-unit-roster.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test wal_payload::cont1577_prepare_fixed_owner_floor_rejects_before_opening_any_image ... CONT1577_PHYSICAL_ROSTER owner_rows=0,1,4096 one_short_zero_opens=true exact_wire=true PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 1.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1717706752 ELAPSED=136.418s EXIT=0

c1583-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3252273152 ELAPSED=389.216s EXIT=0

c1583-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3345625088 ELAPSED=117.377s EXIT=0

c1583-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
assertion `left == right` failed
  left: 3336
 right: 3272
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=101

c1583-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_PUBLICATION_ARC mode=0 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1583_PUBLICATION_ARC mode=1 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
CONT1583_PUBLICATION_ARC mode=2 stale_private_owner=true queued_writer_served=true exact_cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 8.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73015296 ELAPSED=8.807s EXIT=0

c1584-unit-sync.log
error[E0425]: cannot find type `NativeCausalJournal` in this scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=1182527488 ELAPSED=88.214s EXIT=101

c1585-unit-sync.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test native_causal_journal::tests::cont1584_detached_extent_receipt_cannot_publish_wrong_or_unsynced_reservation ... CONT1584_SYNC_RECEIPT profile=0 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
CONT1584_SYNC_RECEIPT profile=1 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
CONT1584_SYNC_RECEIPT profile=2 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 6.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1719713792 ELAPSED=168.609s EXIT=0

c1586-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3266973696 ELAPSED=226.301s EXIT=0

c1586-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=52920320 ELAPSED=0.169s EXIT=0

c1586-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3216371712 ELAPSED=112.922s EXIT=0

c1586-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 121.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99143680 ELAPSED=121.674s EXIT=0

c1586-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 32.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132284416 ELAPSED=33.036s EXIT=0

c1586-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 128.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146567168 ELAPSED=128.955s EXIT=0

c1586-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 312.36s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416620544 ELAPSED=312.438s EXIT=0

c1586-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 10.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84135936 ELAPSED=10.970s EXIT=0

c1586-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 22.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79056896 ELAPSED=22.739s EXIT=0

c1586-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3223552 ELAPSED=0.086s EXIT=0

c1586-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2277376 ELAPSED=0.095s EXIT=0

c1586-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1490944 ELAPSED=0.091s EXIT=0

c1586-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23838720 ELAPSED=0.282s EXIT=0

c1586-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 1.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59727872 ELAPSED=1.173s EXIT=0

c1586-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 5.83s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68079616 ELAPSED=5.922s EXIT=0

c1586-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 4.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68030464 ELAPSED=4.757s EXIT=0

c1586-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=38502400 ELAPSED=1.105s EXIT=0

c1586-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1586-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.101s EXIT=0

c1586-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1586-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1586-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 5.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73416704 ELAPSED=6.005s EXIT=0

c1586-delta.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 1.36s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80637952 ELAPSED=1.514s EXIT=0

c1586-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 31.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129806336 ELAPSED=31.350s EXIT=0

c1586-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1720938496 ELAPSED=149.600s EXIT=0

c1586-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=973074432 ELAPSED=51.513s EXIT=0

c1586-unit.log
test result: ok. 454 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 139.93s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1358381056 ELAPSED=198.845s EXIT=0

c1587-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3237351424 ELAPSED=217.721s EXIT=0

c1587-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3022454784 ELAPSED=97.661s EXIT=0

c1587-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 117.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100352000 ELAPSED=117.974s EXIT=0

c1587-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 32.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132759552 ELAPSED=32.156s EXIT=0

c1587-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 115.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146997248 ELAPSED=115.666s EXIT=0

c1587-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 328.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416178176 ELAPSED=328.790s EXIT=0

c1587-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 10.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83791872 ELAPSED=10.518s EXIT=0

c1587-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 24.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78811136 ELAPSED=24.160s EXIT=0

c1587-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3047424 ELAPSED=0.086s EXIT=0

c1587-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.092s EXIT=0

c1587-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2424832 ELAPSED=0.088s EXIT=0

c1587-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24395776 ELAPSED=0.250s EXIT=0

c1587-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60264448 ELAPSED=0.577s EXIT=0

c1587-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 5.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67821568 ELAPSED=5.458s EXIT=0

c1587-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 5.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68120576 ELAPSED=5.371s EXIT=0

c1587-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=26836992 ELAPSED=0.569s EXIT=0

c1587-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.091s EXIT=0

c1587-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6356992 ELAPSED=0.088s EXIT=0

c1587-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1587-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1587-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 173 filtered out; finished in 33.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129773568 ELAPSED=33.369s EXIT=0

c1588-unit-global.log
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1347833856 ELAPSED=61.276s EXIT=101

c1590-unit-global.log
error[E0425]: cannot find type `ReplayMap1257` in this scope
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=833904640 ELAPSED=37.359s EXIT=101

c1591-unit-global.log
error[E0277]: the trait bound `Vec<AllocatedOrdMap1257<PayloadVec<CanonicalEqKey>, _, _>, _>: Default` is not satisfied
error[E0283]: type annotations needed
PROCESS_GROUP_RSS_SAMPLED_PEAK=823128064 ELAPSED=30.905s EXIT=101

c1592-unit-global.log
assertion `left == right` failed
  left: 64
 right: 0
test differential_program::ordered_occurrence1105::cont1591_global_join_root_retains_exact_coefficients_and_role_array ... CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1343049728 ELAPSED=53.988s EXIT=101

c1593-unit-global.log
test differential_program::ordered_occurrence1105::cont1588_global_join_signed_class_tracks_native_backing_across_exact_cow ... CONT1588_GLOBAL_CLASS signs=true exact_COW=true limbs_retained=true one_short=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1591_global_join_root_retains_exact_coefficients_and_role_array ... CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1351864320 ELAPSED=83.857s EXIT=0

c1594-unit-global.log
test differential_program::ordered_occurrence1105::cont1588_global_join_signed_class_tracks_native_backing_across_exact_cow ... CONT1588_GLOBAL_CLASS signs=true exact_COW=true limbs_retained=true one_short=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1591_global_join_root_retains_exact_coefficients_and_role_array ... CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 472 filtered out; finished in 7.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1355317248 ELAPSED=96.177s EXIT=0

c1595-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3082682368 ELAPSED=99.613s EXIT=0

c1596-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3280203776 ELAPSED=178.545s EXIT=0

c1596-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3416145920 ELAPSED=104.487s EXIT=0

c1596-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 30.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130519040 ELAPSED=30.201s EXIT=0

c1596-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 9.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82698240 ELAPSED=9.839s EXIT=0

c1596-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 20.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78995456 ELAPSED=20.877s EXIT=0

c1596-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.099s EXIT=0

c1596-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35594240 ELAPSED=0.187s EXIT=0

c1596-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.178s EXIT=0

c1596-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.37s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23449600 ELAPSED=0.433s EXIT=0

c1596-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59314176 ELAPSED=0.738s EXIT=0

c1596-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 4.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67252224 ELAPSED=4.800s EXIT=0

c1596-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 4.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67231744 ELAPSED=4.709s EXIT=0

c1596-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 1.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25198592 ELAPSED=1.078s EXIT=0

c1596-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24698880 ELAPSED=0.191s EXIT=0

c1596-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=815104 ELAPSED=0.205s EXIT=0

c1596-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.122s EXIT=0

c1596-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1596-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 5.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=72699904 ELAPSED=6.046s EXIT=0

c1596-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 29.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129011712 ELAPSED=29.349s EXIT=0

c1596-unit-global.log
test differential_program::ordered_occurrence1105::cont1588_global_join_signed_class_tracks_native_backing_across_exact_cow ... CONT1588_GLOBAL_CLASS signs=true exact_COW=true limbs_retained=true one_short=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1591_global_join_root_retains_exact_coefficients_and_role_array ... CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1596_global_retained_class_lookup_charges_real_equal_text_request ... CONT1596_GLOBAL_CANONICAL probes=1 bound_read_bytes=16384
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 472 filtered out; finished in 6.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1353809920 ELAPSED=69.889s EXIT=0

c1597-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{

c1597-unit-global.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 6.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1351733248 ELAPSED=72.729s EXIT=0

c1597-unit-scalar.log
test cont1597_native_scalar_product_carries_without_repeated_allocation ... CONT1597_SCALAR_PRODUCT roles=7 wide=true same_exact=true one_backing=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=174178304 ELAPSED=0.484s EXIT=0

## Files changed from exact CONT1286
- crates/kernel-durability/src/descriptor/revision.rs
- crates/kernel-durability/src/lib.rs
- crates/kernel-durability/src/native_causal_journal.rs
- crates/kernel-durability/src/native_causal_journal/migration_graph1096.rs
- crates/kernel-durability/src/store.rs
- crates/kernel-durability/src/store/retention_cut748.rs
- crates/kernel-durability/src/store/tests.rs
- crates/kernel-durability/src/store/transition.rs
- crates/kernel-durability/src/tests.rs
- crates/kernel-durability/src/wal_payload.rs
- crates/kernel-plan/src/direct_relation_root.rs
- crates/kernel-plan/src/native_storage/chunk_authority_cont62_rnd.rs
- crates/kernel-plan/src/recovery.rs
- crates/kernel-plan/src/runtime_impl/bundle/rowless_durable370.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/transition.rs
- crates/kernel-plan/src/test_parts/segment_06.rs
- crates/kernel-plan/src/test_parts/segment_07.rs
- crates/kernel-plan/tests/cont748_selective_publication.rs
