# CONT1297: fused admitted physical and native cold proofs

UTC начала 2026-12-03T16:24:21+00:00, cut 2026-12-03T16:44:21.089712+00:00, elapsed 1200s.
Кандидат 1700. Checked existing source-aware algebra in archived logical Query, genuine no-copy transfer and exact closed provenance. Scope from validation below.

Вердикт текущего среза: ZDM 17/17 (original acceptance); #14 and #17 closed, #16 final crash recertification 72/72. PASS653 SQLite performance remains 6/7.

Прежний временный диск недоступен после reconnect: старые CONT1281/1538 не выданы за восстановленные.
Точная доступная база: CONT1296 candidate 1694, SHA256 830db816c8e9fe351d4bd8b0df6b9248d60c2dd7c143710958c990f2a019f5b8. Rust 1.100.0.
Базовый повторный check: 0.

- Новый эксперимент 1541 показал exact same-ID/relink direct oracle, затем original integrated oracle обнаружил расхождение счёта. Не подгонять ожидаемое по счётчику. Исправленная независимая интеграционная проверка строит множества из исходного/целевого PhysicalRowId, I64 rows и FIFO neighbor transitions.
- Bitmap-rank invariant: slot i maps to popcount(mask & ((1<<i)-1)); edit toggles exactly one bit and inserts/removes at that rank. Single dense native Value array keeps borrowed nested owners, not one outer Arc per value. Independent 512 sparse transitions and exact original wire. Isolated allocator-probe 64 dense runs: old/new allocations 4,160/64; grows 0/192; requested bytes 278,528/184,320. These are allocator requests, not a latency or all-shapes speed guarantee.
- Путь fresh allocation, открытый полный hot/cold accounting и общий duration критической секции не объявлены доказанными. Only the exact verified original domain is certified; see current verdict above, distinct from the historical scope notes.
- Cargo offline locked check -j2 / test -j1, CARGO_INCREMENTAL=0, CARGO_PROFILE_TEST_DEBUG=0, CARGO_PROFILE_TEST_CODEGEN_UNITS=256. 4 GiB RLIMIT_DATA и измерение суммарного RSS группы процесса; не cgroup certification. Scope kernel-plan: оригинальные проверяемые test bodies и их workers, неизменённая регистрация отдельно типизирована.

## Historical evidence and red experiments
- Isolated same-native Join: on genuine dormant left and retained right input plus a right deletion, the exact final pairs/FIFO match the immutable old algorithm and an independent 3-pair list. 34→32 actual canonical probes and 12,752→12,464 B requested covered peak for this shape only, not wall time.
- Typed PREPARE metadata owns fixed 61-byte header/checksum and 28 bytes per Physical owner, before opening a frame. Restricted sink checks exact bytes in independent 0/1/4096 cases and refuses one-short with zero payload-owner opens. Real original cold/delta/native proofs separately tracked per candidate.
- Direct explicit 400×400→2 initial cold execution + B1/physical same-budget test original output and wire matched in 1574, but un-dropped durable images retained 3,336 B. No promotion based on that red test. Forward 1578 independently derived 3,272 B for fixed arrays and exposed the remaining 64 B. The forward test now treats the calculated fixed arrays plus the original Arc fund header as distinct owners; no version with a red last-release is selected.
- Some scoped test-only sources were invoked without --lib and the non-test library correctly failed. Those source-registration errors are not claimed as runtime regressions or hidden; exact production registration has the separate check ledger, and scoped --lib runs remain independent.

## Forward candidate evidence, not a closure claim
- Exact native prepared-image metadata comparison uses one pinned relational roster and verifies every decoded owner id, next occurrence slot and image length before taking the original immutable Arc; cold recovery still builds and verifies independent owners. The residual registry still builds the original first roster, with mandatory fixed-width metadata admitted before the scan.
- Exact off-turn sync applies only to optimistic online reservation and only the identical old inode; the authority is verified again under a fresh writer turn before permitting PREPARE. Three writer-overlap/rebase/cold-compaction cases and three wrong-reservation/stale/exact-I/O-error cases only prove this scope. Strict/fenced and publication fsync, plus the conditional bound for OS storage scheduling, remain outside.
- Forward Global work: independently reproduced old map-page refund into wrong cut; observed classes/role arrays/limbs now have distinct retained owners. c1596 focused six cases: 100-bit accumulator, 2,000-bit signed cancellation, last drop, exact 16,384 bytes for one comparator over two separate 8 KiB texts, native N4096 weighted sum and old multiway/tree oracles. Full original runtime/owner suite is separate and not attributed to this checkpoint.

## Forward retained migration and aggregate owner work
- Projected TreeGroup children preserve old role arrays by Arc, one exact layout per generation (independent 344 B, both local one-short and shared-pool Busy tested in the corrected fixture). Witness holds one Arc for raw and order arrays, retains native map issuing pages, meters borrowed raw comparison (independent 16,384 B, refused at minus one), and drops to zero after last pin. Projected Debt closed-root key no longer partitions then seeks rank: its one canonical borrowed descent compares only the values in the existing fixed coordinate schema. Retained conditioned directory pages use new replay ownership at both levels, with original coefficients and keys retained. Check selected source number; unmerged forward experiments are not closure evidence.
- A zero-change exact-source retry can reuse sealed prior relation catalog and Physical descriptor array as-is. The exact Arc identities of source and transport and current Registry validation epoch, checked empty durable suffix, and absence of external recipes/replay are prerequisites. A newer target revision only rebinds the sparse catalog head. Old original archive/kernel authority checks remain mandatory.
- Fused native birth/delete/relink is forward research after this candidate set unless separately selected: original fresh stage and later edit stage were both rehashing and could copy the same chunk; after one combined typed authority the final affected chunk IDs and retained layouts must be independently validated under the original caps.
- Projected/right debt and GroupJoin class and member roots now retain their actual issuing allocator. Original representative survives equiv-class deletion with exact mass 2→1 and zero after last pin. 1,025-bit exact debt limbs and more than 2,000-bit signed cancellation stay exact and preserve prior owner. Grouped Sum final typed lookup is measured; full old threshold, finite rank and signed FIFO still required.
- Existing Physical descriptor can borrow the same immutable roster if all exact inherited nodes and slots are unchanged. Recompute the checked changed leaf and only then COW the roster. No shortcut on equal bytes alone. Independent edited relation order and slot corruption still rejected. Descriptor wire encoding / cold verification and the unresolved writer bound are not eliminated.
- Candidate 1621's type-check exposed three legacy forged-test fixture write-through-Arc errors: tests now explicitly clone the vector for their deliberately malformed independent data, before 1622 verification. No weakened oracle.

## Native route comparison, scoped allocator and wall clock
- Independent c1630 ABBA, 16 samples per route on the same 400×400→2 pinned native input, same typed FIFO and physical wire. Medians 3,960 μs explicit cold native vs 44,343 μs full retained ordered graph, 10,308 vs 507,268 B requested in native/persistent/physical/metadata/value domains, and 3,336 vs 611,032 B still leased while their respective owners are pinned. Both last releases zero. Test-profile shape, not a general benchmark. Do not remove the compact existing path by just routing everything to the costlier retained graph. The mathematical semantics and observed admission should be shared; transient-only and retained representations have different obligations.
- Physical production attempt carries native birth/retire/update/relink through one private dirty frontier and one hash/directory pass. Original typed update-only scope and exact historical chosen-source runtimes decide whether it can be promoted.

## Forward progress (not attributed to the selected source)
- c1640/1641 deliberately not promoted: the original integrated independent check found a new fixed 32-slot allocation where the old exact partial I64 chunk has four slots; the unfunded exact window also retained a scoped reservation after returning. No expectation or production cap was raised. c1646 computes final partial-chunk capacity before any allocation and separates funded resident ownership from unfunded scoped scratch. Original two disputed fixtures now pass exactly (c1646: independent chunk set (0, 12, 24, 25), unchanged original generations in three profiles; original one-byte window 9,936 B with exact B1/wire). Direct 130+33 mixed fixture returns exact old wire/physical root and one-shot same four changes, 9,616 B arrays plus replay fund, 11,851 B total dirty (11,705 chunk +146 root/free metadata), one byte short no admitted hash, last archive pin goes to zero. The full c1646 runtime remains separate.
- c1639 scoped exact lexicographic interval is a shared mathematical primitive for hot and independent cold conditioned keys. 64 independently allocated 8 KiB texts with 64 exact matching rows: 278,528 B compared vs at least 1,048,576 B for a naive matching-row rescan. Existing arithmetic remains wide, including independent >2^64 debt. This is measured text read requests, not a whole-query cap or latency.
- c1644 bulk native captured Scan fully stages the two existing FIFO/identity indices no route change; 128 shuffled stable IDs, same raw pointers, 45,328 B exact covered peak, one-short rejects with neither index installed, last pin zero. ABBA c1645 after this change: explicit/retained medians 2,623/19,927 μs, 10,308/339,156 B requested, 3,336/546,552 B retained, same cold wire; the nontrivial exact allocator reduction in retained path is 507,268→339,156 B, but keeping required full retained proof still costs more on this sparse shape. Ambient timing varied, no cross-binary universal speed factor.
- Exact integrated c1651 repeats all 18 factorized Q/I/H cohorts at the selected source. Native lease-phase samples: 54 each reserve, extent chunk, exact fsync receipt rejoin, and native prepare/commit publication. Hold maxima respectively 25.300, 0.120, 0.011 and 3.087 ms; retry/wait samples are distinct and no absolute scheduler, I/O, or fenced-tail bound follows. Early errored fenced owner destruction now occurs after releasing writer authority.
- Separate c1654 direct Pointwise oracle: pinned source 256, 128 accepted odd handles, 10,912 B exact fixed layout plus 64 B fund through last archive pin, cold and wire equality, final zero. Not claiming this candidate as selected if complete integration and exact lower suites are unfinished.
- Exact c1665 original three-profile matrix now measures the new locator independently: 33,656 B each, from direct page, route and native-buffer inventory, with immutable TypedColumns/relink oracle unchanged. Pointwise bootstrap separately owns 5,288 B locator over 10,912 B fixed plus 64 B fund; physical archive keeps 10,912+64 only, then zero.
- c1669 instrumented exact same executable, EXIT 0: 18 closed intervals (max 36.453 ms), 18 final fenced holds (max 36.161 ms), initial pins (4.702 ms max), retry pins (0.711 ms max), 252 ordinary holds max 12.225 ms/waits max 28.056 ms. Distinguish closed duration, holder duration, queue wait and eventual service; the sample had no parked ordinary turns during the closed interval. Still no static entire-cap I/O/call bound or absolute OS/device deadline.
- c1684 stable exact forward: same original native owner/dirty/independent FIFO checks, accounted B1 class/member/identity pages 101,632 B each physical profile plus unchanged locator and Order allocations. Pointwise projected 128 of 256: independently split 10,912 B physical, 5,288 B locator, 7,008 B B1 and 64 B fund; 23,272 B before retiring live roots, only physical/fund stay in archive until last drop.
- c1685 separately verified (18 actual queued closed cohorts, 126 real stale calls drained, 126 fresh reformed COMMIT, independent durable prefix; scope only). Synchronized test hook ensures tickets really enqueue while closed; elapsed includes the hook, not production ceiling. Forward combined c1692+ requires these exact effects plus independent rejection of independently redecoded equal context inside closed fence, and original bounded descriptor/physical/WAL checks on the final source.
- Forward c1692 exact types and lower tests PASS, including original independent nested typed source oracle c1690; native scoped executable linked, initial three-profile B1 and same physical-owner matrix green; only a fully completed matrix can be selected. Selected c1694 verifies actual fenced journal I/O calls in 18 exact cohorts (one extent chunk each; total measured writes 8,601–14,731 B), and adds original 36 live-reference/84 lifecycle native scenarios to the exact original regression suite. Expected successful bounded native route has k≤256 chunk calls plus 9 control write_all calls; 4 sync_data, one sync_all and one set_len. Retain the distinction between API invocation counts, OS/nonce/physical service time, and total writer duration.
- c1695 candidate eliminates walking an entire prior arena segment chain in each residual read: persistent ordered floor directory over append-only disjoint offsets, unchanged wire, pins same segment Arc; direct independent comparison to positional oracle over 257 segments/28,000 probes including gaps and old Arc pins passed EXIT 0; exact combined integration controls whether it is selected. This is not yet a promotion or a measured speed claim.
- Fixed-size resource terms already enforced by the encoder: residual native stored pack ≤16 MiB including the Encrypted actual sealed length, 64 KiB chunk grants imply at most 256 writes plus final exact sync; 65,536 node records, 262,144 arena reads, 256 predecessor packs (final PREPARE checks at most one additionally reserved extent), 4096 prerequisites at bounded residual. These terms are kept separate from suffix replay, page encode CPU and OS/device service; do not treat them as elapsed.
- Exact selected-forward c1678 closed-fence profiling, 18/18 EXIT 0: max observed closed interval 99.557 ms, holder 99.320 ms, initial pin 0.675 ms, retry pin 0.151 ms. c1674 had smaller samples below; these are not a controlled A/B or a service bound. In particular these phase runs do not place a newly observed writer ticket *inside* the fence. c1685 adds that separate actual queued-fence test and the selected c1694 run repeats it successfully.
- Static ordering sub-proof (#17, not closure). With q earlier ordinary tickets and a single active migration, upon holder release yield-to-writer is set under the FIFO lane lock. While open, at most q+1 holder turns interpose before the ticket; closed admission is a separate interval. Under explicit service assumptions this gives residual-in-flight + (q+1)H_open + qW_ordinary + F_closed, where H and W must bound actual kernel/device service, not sample maxima. If additional migrations already have earlier activation tickets, each corresponding closed interval is a separate term; no younger ordinal can overtake. Original distinct scope limits: 256 suffix records, 4096 mutations, 8 MiB suffix, 1,048,576 fanout units, actual graph Work 65,536, 16 MiB residual inspected/4096 fragments and 64 KiB extent chunks. These limits alone do not prove the entire encoder/manifest/WAL/OS service bound.
- Exact merged c1674 closed-fence matrix reprofiled (18/18): maximum observed closed interval 35.329 ms; complete native fenced holder 34.892 ms; initial pin 0.559 ms and retry pin 0.062 ms. Production byte/chunk policies unchanged; does not establish a wall-clock worst case.
- c1678 independent B1 signed class + label swap test verifies exact final FIFO and class index, same old pages, no intermediate duplicate label, plus one-short refusal unchanged. Removes duplicate touched identity table and charges actual roster. c1679 forward generalizes touched classes to dense private ordinals, sorting event coordinates rather than source Text per occurrence; subsequent c1684 extends actual observer into class membership and identity maps. Red or unfinished candidates remain unpromoted.
- c1673 lower-only native sorted stream proof EXIT 0: exact n−1 adjacency comparisons across heterogeneous page layouts, full mandatory extent admitted before opening any stream entry, no intermediate roster. c1674 merges this and the real pinned epoch only after full native checks.
- Forward #17 c1669 (separate source): move the retained schema epoch onto the exact source SchemaBinding Arc, so the closed path does not deep-clone the whole source context. The original verified epoch/program equality checks and cold reconstruction remain. Forced real final fence via legal retry count: 18/18 Directory/SingleFile/Encrypted × Building/Staged × 1/4/16 guarded factorized Q/I/H (up to 1,291,467,970 exact logical mass), source pointer reuse and ticket/credit/cold-history conservation. This is measured scoped evidence, not unconditional pause or gate closure.
- Forward #14 c1670 primitives: one scalar positional propagation bit for actual changed maximum, exact deletion repartition coordinates. Persistent native separator rebuild never re-compares compound payload after admitted route across 8192 insert + 8192 delete in a test whose unadmitted Eq/Ord panics. Full exact kernel-query 471 passed, 21 inherited ignored; transport suite 40 plus integration/doc scopes as logged. Combined native runtime c1671 not yet selected until full matrix.
- Exact c1661 lower Rust libraries pass including independent 4,096-coordinate B1 rank/select with owner/layout and one-short checks; original runtime integration found 514,344 vs old 480,688 B after adding charged locator. c1665 uses exact FIFO membership and independently inventories live Native B1–Physical locator leaf + route + header owners, no count fitting, no raised caps. Only claim this merged source if full c1665 certification ledger passes.
- Separate c1658 native Persistent locator: 86 unit tests EXIT 0 incl. exact independent old/new COW page owners, correct fused suffix, malformed input cleanup and last-drop zero; merged canonical native runtime check and regressions are separate.
- Forward #17 measurement c1645: all 18 Directory/SingleFile/Encrypted x Building/Staged x 1/4/16 writer cohorts passed with a six-role exact factorized Count (up to 1,291,467,970 logical matches), guarded mixed edits, causal history, ticket conservation, exact cold/compaction. 252 instrumented ordinary writer turns: measured hold max 53.344 ms and wait max 24.327 ms; lease-holder cohort maximum 70.975 ms. Counts cover only marked scopes; no unconditional scheduler/storage ceiling, not gate closure, and c1645 does not pass all original regressions as a base.
- c1648 rankless cold debt now keeps the same original outer FIFO vector in place, no unadmitted copy; exact support/meter binding, source-shaped cold key/contraction observations and remaining composition are being integrated.

## Deeper native experiments
- Exact Tree postings scope measured 4,432 B initial peak by independent inner/outer geometry, bytes held by both original owner generations through COW, and zero after last drop. Direct canonical owner occupies exactly one word like the removed Arc wrapper.
- Retained observed Global ownership and native scalar contraction do not remove the preexisting explicit evaluation engine; whole #14 requires all owner/mutation/normalization/rank/cold ledgers, not the improvement of this one subset.
- RowLocal roster live scan/read work remains in progress under separate exact candidates. A new success outside the selected source is not attributed to this archive.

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

c1596-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=29233152 ELAPSED=0.170s EXIT=0

c1596-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3416145920 ELAPSED=104.487s EXIT=0

c1596-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 123.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98603008 ELAPSED=123.141s EXIT=0

c1596-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 30.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130519040 ELAPSED=30.201s EXIT=0

c1596-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 113.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147501056 ELAPSED=113.954s EXIT=0

c1596-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 304.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416456704 ELAPSED=304.216s EXIT=0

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

c1596-delta.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80490496 ELAPSED=1.133s EXIT=0

c1596-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 29.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129011712 ELAPSED=29.349s EXIT=0

c1596-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1708711936 ELAPSED=140.602s EXIT=0

c1596-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=978690048 ELAPSED=56.661s EXIT=0

c1596-unit-global.log
test differential_program::ordered_occurrence1105::cont1588_global_join_signed_class_tracks_native_backing_across_exact_cow ... CONT1588_GLOBAL_CLASS signs=true exact_COW=true limbs_retained=true one_short=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1591_global_join_root_retains_exact_coefficients_and_role_array ... CONT1591_GLOBAL_ROOT exact_count_bits=100 native_roles=3 retained_sum=true exact_COW=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1596_global_retained_class_lookup_charges_real_equal_text_request ... CONT1596_GLOBAL_CANONICAL probes=1 bound_read_bytes=16384
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 472 filtered out; finished in 6.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1353809920 ELAPSED=69.889s EXIT=0

c1596-unit.log
test result: ok. 457 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 137.68s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1351917568 ELAPSED=205.462s EXIT=0

c1597-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3275665408 ELAPSED=226.363s EXIT=0

c1597-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=56053760 ELAPSED=0.330s EXIT=0

c1597-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3141468160 ELAPSED=121.966s EXIT=0

c1597-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 112.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99344384 ELAPSED=112.591s EXIT=0

c1597-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 32.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131555328 ELAPSED=32.164s EXIT=0

c1597-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 133.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147091456 ELAPSED=133.371s EXIT=0

c1597-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 337.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416919552 ELAPSED=337.445s EXIT=0

c1597-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 13.96s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83836928 ELAPSED=14.022s EXIT=0

c1597-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 24.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79319040 ELAPSED=24.811s EXIT=0

c1597-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2117632 ELAPSED=0.090s EXIT=0

c1597-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2285568 ELAPSED=0.106s EXIT=0

c1597-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1507328 ELAPSED=0.091s EXIT=0

c1597-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23588864 ELAPSED=0.346s EXIT=0

c1597-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 1.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59953152 ELAPSED=1.403s EXIT=0

c1597-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 7.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67850240 ELAPSED=7.325s EXIT=0

c1597-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 6.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67182592 ELAPSED=6.963s EXIT=0

c1597-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25964544 ELAPSED=0.845s EXIT=0

c1597-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.089s EXIT=0

c1597-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.094s EXIT=0

c1597-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1593344 ELAPSED=0.099s EXIT=0

c1597-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=31870976 ELAPSED=0.349s EXIT=0

c1597-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 6.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73187328 ELAPSED=7.066s EXIT=0

c1597-delta.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 1.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80547840 ELAPSED=2.373s EXIT=0

c1597-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 29.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129314816 ELAPSED=30.020s EXIT=0

c1597-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1710493696 ELAPSED=139.144s EXIT=0

c1597-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=960331776 ELAPSED=60.726s EXIT=0

c1597-unit-global.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 6.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1351733248 ELAPSED=72.729s EXIT=0

c1597-unit-scalar.log
test cont1597_native_scalar_product_carries_without_repeated_allocation ... CONT1597_SCALAR_PRODUCT roles=7 wide=true same_exact=true one_backing=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=174178304 ELAPSED=0.484s EXIT=0

c1597-unit.log
test result: ok. 457 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 144.04s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1350623232 ELAPSED=215.427s EXIT=0

c1598-unit-global.log
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=829992960 ELAPSED=31.320s EXIT=101

c1599-unit-global.log
test differential_program::ordered_occurrence1105::cont1598_tree_class_key_aliases_direct_native_payload_without_wrapper ... CONT1598_DIRECT_TREE_CLASS one_atom_owner=true same_index_width=true no_outer_arc=true PASS
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 18.95s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1360908288 ELAPSED=79.157s EXIT=0

c1600-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3282935808 ELAPSED=239.509s EXIT=0

c1600-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=27983872 ELAPSED=0.509s EXIT=0

c1600-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2628173824 ELAPSED=122.021s EXIT=0

c1600-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 110.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98353152 ELAPSED=110.081s EXIT=0

c1600-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 33.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132833280 ELAPSED=33.858s EXIT=0

c1600-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 153.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147087360 ELAPSED=153.468s EXIT=0

c1600-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 357.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416382976 ELAPSED=357.249s EXIT=0

c1600-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 11.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81489920 ELAPSED=11.505s EXIT=0

c1600-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 23.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79351808 ELAPSED=23.311s EXIT=0

c1600-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1600-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5566464 ELAPSED=0.090s EXIT=0

c1600-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=13131776 ELAPSED=0.088s EXIT=0

c1600-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23298048 ELAPSED=0.167s EXIT=0

c1600-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60182528 ELAPSED=0.491s EXIT=0

c1600-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 5.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67452928 ELAPSED=5.539s EXIT=0

c1600-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 7.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67612672 ELAPSED=7.848s EXIT=0

c1600-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=33808384 ELAPSED=0.668s EXIT=0

c1600-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1600-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1600-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.088s EXIT=0

c1600-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1600-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 5.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74166272 ELAPSED=5.260s EXIT=0

c1600-delta.log
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 1.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80154624 ELAPSED=1.290s EXIT=0

c1600-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 174 filtered out; finished in 32.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129155072 ELAPSED=32.221s EXIT=0

c1600-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1697914880 ELAPSED=139.705s EXIT=0

c1600-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=972591104 ELAPSED=55.833s EXIT=0

c1600-unit-global.log
test differential_program::ordered_occurrence1105::cont1598_tree_class_key_aliases_direct_native_payload_without_wrapper ... CONT1598_DIRECT_TREE_CLASS one_atom_owner=true same_index_width=true no_outer_arc=true PASS
test differential_program::ordered_occurrence1105::cont1600_tree_posting_pages_keep_their_issuing_preview_and_refuse_one_short ... CONT1600_NATIVE_TREE_POSTINGS exact_peak=4432 two_original_owners=true one_short=true last_drop=0 PASS
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 475 filtered out; finished in 21.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1359380480 ELAPSED=83.178s EXIT=0

c1600-unit.log
test result: ok. 459 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 151.53s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1357398016 ELAPSED=214.257s EXIT=0

c1601-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=3580874752 ELAPSED=85.495s EXIT=101

c1602-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0594]: cannot assign to data in dereference of `DurableRowLocalRoster1601`
error[E0594]: cannot assign to data in dereference of `DurableRowLocalRoster1601`
error[E0594]: cannot assign to data in dereference of `DurableRowLocalRoster1601`
error[E0594]: cannot assign to data in dereference of `DurableRowLocalRoster1601`
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2401742848 ELAPSED=97.963s EXIT=101

c1603-unit-global.log
test differential_program::ordered_occurrence1105::cont1603_tree_global_root_owns_native_role_layout_and_limbs ... CONT1603_TREE_GLOBAL_ROOT native_roles=3 posting_slots=4 exact_mass=true last_drop=0 PASS
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 478 filtered out; finished in 21.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1353322496 ELAPSED=103.118s EXIT=0

c1604-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0596]: cannot borrow data in a `&` reference as mutable
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3399704576 ELAPSED=117.856s EXIT=101

c1605-unit-global.log
test differential_program::ordered_occurrence1105::cont1603_tree_global_root_owns_native_role_layout_and_limbs ... CONT1603_TREE_GLOBAL_ROOT native_roles=3 posting_slots=4 exact_mass=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1605_tree_separator_message_predecessor_owns_pages_and_wide_mass ... CONT1605_TREE_SEPARATOR wide_mass=true retained_pages=true last_drop=0 PASS
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 478 filtered out; finished in 19.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1360506880 ELAPSED=109.693s EXIT=0

c1606-unit-global.log
test differential_program::ordered_occurrence1105::cont1605_tree_separator_message_predecessor_owns_pages_and_wide_mass ... CONT1605_TREE_SEPARATOR wide_mass=true retained_pages=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1606_top_selection_retains_original_order_pages_through_delete_all ... CONT1606_TOP_NATIVE_SELECTION distinct_rows=4 ties=2 pages=232 delete_all=true last_drop=0 PASS
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 479 filtered out; finished in 2.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1360150528 ELAPSED=73.156s EXIT=0

c1607-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3378302976 ELAPSED=117.370s EXIT=0

c1607-unit-roster.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test native_causal_journal::tests::cont1584_detached_extent_receipt_cannot_publish_wrong_or_unsynced_reservation ... CONT1584_SYNC_RECEIPT profile=0 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
CONT1584_SYNC_RECEIPT profile=1 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
CONT1584_SYNC_RECEIPT profile=2 wrong_reservation_refused=true stale_source_refused=true exact_failed_poisoned=true PASS
test wal_payload::cont1577_prepare_fixed_owner_floor_rejects_before_opening_any_image ... CONT1577_PHYSICAL_ROSTER owner_rows=0,1,4096 one_short_zero_opens=true exact_wire=true PASS
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 740 filtered out; finished in 2.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1705566208 ELAPSED=138.663s EXIT=0

c1608-unit-global.log
test differential_program::ordered_occurrence1105::cont1575_empty_left_join_sweeps_each_final_pair_once ... CONT1575_NATIVE_JOIN pairs=3 old_probes=31 new_probes=29 old_layout=13424 new_layout=13328 fifo=true PASS
test differential_program::ordered_occurrence1105::cont1606_top_selection_retains_original_order_pages_through_delete_all ... CONT1606_TOP_NATIVE_SELECTION distinct_rows=4 ties=2 pages=232 delete_all=true last_drop=0 PASS
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 478 filtered out; finished in 5.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1354805248 ELAPSED=70.538s EXIT=0

c1610-unit-global.log
test differential_program::ordered_occurrence1105::cont1575_empty_left_join_sweeps_each_final_pair_once ... CONT1575_NATIVE_JOIN pairs=3 old_probes=30 new_probes=28 old_layout=13424 new_layout=13056 fifo=true PASS
test differential_program::ordered_occurrence1105::cont1606_top_selection_retains_original_order_pages_through_delete_all ... CONT1606_TOP_NATIVE_SELECTION distinct_rows=4 ties=2 pages=232 delete_all=true last_drop=0 PASS
test differential_program::ordered_occurrence1105::cont1610_fiber_members_edit_private_page_and_retain_original_fifo ... CONT1610_NATIVE_FIBERS rows=128 original_pages=9792 exact_fifo=true old_pin=true last_drop=0 PASS
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 478 filtered out; finished in 4.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1366093824 ELAPSED=61.728s EXIT=0

c1612-unit-roster.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 1.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1718280192 ELAPSED=147.107s EXIT=0

c1613-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3275821056 ELAPSED=196.562s EXIT=0

c1613-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=44380160 ELAPSED=0.164s EXIT=0

c1613-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3005038592 ELAPSED=95.900s EXIT=0

c1613-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 111.27s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99418112 ELAPSED=111.354s EXIT=0

c1613-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 36.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130498560 ELAPSED=36.513s EXIT=0

c1613-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 144.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147390464 ELAPSED=144.266s EXIT=0

c1613-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 333.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416493568 ELAPSED=333.264s EXIT=0

c1613-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 10.27s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84111360 ELAPSED=10.346s EXIT=0

c1613-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 25.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79187968 ELAPSED=25.229s EXIT=0

c1613-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=9138176 ELAPSED=0.087s EXIT=0

c1613-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.086s EXIT=0

c1613-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1613-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23552000 ELAPSED=0.257s EXIT=0

c1613-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.61s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59666432 ELAPSED=0.665s EXIT=0

c1613-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 5.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67854336 ELAPSED=5.189s EXIT=0

c1613-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 6.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67772416 ELAPSED=6.148s EXIT=0

c1613-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28688384 ELAPSED=0.782s EXIT=0

c1613-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4157440 ELAPSED=0.095s EXIT=0

c1613-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.085s EXIT=0

c1613-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.138s EXIT=0

c1613-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1613-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 5.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73572352 ELAPSED=5.376s EXIT=0

c1613-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62431232 ELAPSED=0.424s EXIT=0

c1613-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 1.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82624512 ELAPSED=1.514s EXIT=0

c1613-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 35.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128409600 ELAPSED=35.342s EXIT=0

c1613-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 742 filtered out; finished in 0.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1700343808 ELAPSED=159.040s EXIT=0

c1613-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=972451840 ELAPSED=55.573s EXIT=0

c1613-unit.log
test result: ok. 463 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 136.43s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1350107136 ELAPSED=183.628s EXIT=0

c1614-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3284086784 ELAPSED=229.150s EXIT=0

c1614-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1614-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=56352768 ELAPSED=0.163s EXIT=0

c1614-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3241422848 ELAPSED=140.967s EXIT=0

c1614-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 111.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99696640 ELAPSED=111.765s EXIT=0

c1614-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 32.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130498560 ELAPSED=32.075s EXIT=0

c1614-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 129.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147030016 ELAPSED=129.722s EXIT=0

c1614-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 318.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417910784 ELAPSED=319.052s EXIT=0

c1614-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 11.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83845120 ELAPSED=11.127s EXIT=0

c1614-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 23.24s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78688256 ELAPSED=23.271s EXIT=0

c1614-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1614-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1614-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1605632 ELAPSED=0.094s EXIT=0

c1614-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22614016 ELAPSED=0.183s EXIT=0

c1614-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59478016 ELAPSED=0.818s EXIT=0

c1614-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 6.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67317760 ELAPSED=6.579s EXIT=0

c1614-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 5.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67219456 ELAPSED=5.707s EXIT=0

c1614-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24727552 ELAPSED=0.821s EXIT=0

c1614-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=13361152 ELAPSED=0.088s EXIT=0

c1614-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.084s EXIT=0

c1614-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3112960 ELAPSED=0.091s EXIT=0

c1614-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_INITIAL_NATIVE_EVAL rows=2 scan_requested_peak=96240 shared_reserved=102313
CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1614-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 6.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73400320 ELAPSED=6.982s EXIT=0

c1614-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62484480 ELAPSED=0.516s EXIT=0

c1614-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 1.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80515072 ELAPSED=1.580s EXIT=0

c1614-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 34.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128851968 ELAPSED=34.122s EXIT=0

c1614-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1716379648 ELAPSED=142.560s EXIT=0

c1614-transport.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=971632640 ELAPSED=54.215s EXIT=0

c1614-unit.log
test result: ok. 463 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 119.32s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1359831040 ELAPSED=168.750s EXIT=0

c1615-unit-global.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 479 filtered out; finished in 24.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1358815232 ELAPSED=95.763s EXIT=0

c1616-unit-global.log
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
error[E0061]: this method takes 3 arguments but 2 arguments were supplied
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=835182592 ELAPSED=35.064s EXIT=101

c1617-unit-global.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 479 filtered out; finished in 27.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1350819840 ELAPSED=96.851s EXIT=0

c1618-unit-global.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 481 filtered out; finished in 27.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1362735104 ELAPSED=86.277s EXIT=0

c1619-unit-global.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 480 filtered out; finished in 62.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1354608640 ELAPSED=125.743s EXIT=0

c1620-unit-global.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 481 filtered out; finished in 10.36s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1356468224 ELAPSED=74.530s EXIT=0

c1621-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
error[E0596]: cannot borrow data in an `Arc` as mutable
error[E0596]: cannot borrow data in an `Arc` as mutable
error[E0596]: cannot borrow data in an `Arc` as mutable
PROCESS_GROUP_RSS_SAMPLED_PEAK=3520032768 ELAPSED=86.261s EXIT=101

c1622-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3278974976 ELAPSED=219.407s EXIT=0

c1622-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3123920896 ELAPSED=97.786s EXIT=0

c1622-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 111.78s
PROCESS_GROUP_RSS_SAMPLED_PEAK=102305792 ELAPSED=111.805s EXIT=0

c1622-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 31.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=137535488 ELAPSED=32.071s EXIT=0

c1622-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 127.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147202048 ELAPSED=127.516s EXIT=0

c1622-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 344.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=419790848 ELAPSED=344.933s EXIT=0

c1622-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 11.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=86110208 ELAPSED=11.856s EXIT=0

c1622-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 23.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80994304 ELAPSED=23.107s EXIT=0

c1622-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1503232 ELAPSED=0.103s EXIT=0

c1622-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.087s EXIT=0

c1622-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.084s EXIT=0

c1622-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=278528 ELAPSED=0.086s EXIT=0

c1622-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24915968 ELAPSED=0.275s EXIT=0

c1622-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62238720 ELAPSED=0.495s EXIT=0

c1622-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 4.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69492736 ELAPSED=4.771s EXIT=0

c1622-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 5.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=70483968 ELAPSED=5.434s EXIT=0

c1622-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.85s
PROCESS_GROUP_RSS_SAMPLED_PEAK=27553792 ELAPSED=0.926s EXIT=0

c1622-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25722880 ELAPSED=0.219s EXIT=0

c1622-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2957312 ELAPSED=0.091s EXIT=0

c1622-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24117248 ELAPSED=0.214s EXIT=0

c1622-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.087s EXIT=0

c1622-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 10.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=75419648 ELAPSED=10.672s EXIT=0

c1622-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.72s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63991808 ELAPSED=0.778s EXIT=0

c1622-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 33.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133357568 ELAPSED=33.266s EXIT=0

c1622-unit.log
test result: ok. 464 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 136.83s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1347018752 ELAPSED=230.142s EXIT=0

c1623-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1362808832 ELAPSED=58.764s EXIT=0

c1623-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 483 filtered out; finished in 18.95s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35512320 ELAPSED=18.998s EXIT=0

c1623-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 483 filtered out; finished in 36.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59809792 ELAPSED=36.782s EXIT=0

c1623-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 1.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20856832 ELAPSED=1.783s EXIT=0

c1623-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 6.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21872640 ELAPSED=6.894s EXIT=0

c1623-cont1334.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1623-cont1618.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=299008 ELAPSED=0.083s EXIT=0

c1624-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1349648384 ELAPSED=131.852s EXIT=0

c1624-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 26.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35561472 ELAPSED=26.727s EXIT=0

c1624-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 41.24s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60239872 ELAPSED=41.273s EXIT=0

c1624-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 3.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20828160 ELAPSED=3.081s EXIT=0

c1624-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 9.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21475328 ELAPSED=9.942s EXIT=0

c1624-cont1334.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1624-cont1618.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.083s EXIT=0

c1624-cont1624.log
assertion failed: matches!(tree_group_owner1623(&mut slot,&spec,&mut
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=101

c1625-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1360134144 ELAPSED=160.644s EXIT=0

c1625-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 20.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35291136 ELAPSED=20.236s EXIT=0

c1625-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 42.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59965440 ELAPSED=42.595s EXIT=0

c1625-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 2.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21213184 ELAPSED=2.180s EXIT=0

c1625-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 6.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22028288 ELAPSED=6.725s EXIT=0

c1625-cont1334.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1625-cont1618.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1625-cont1624.log
assertion failed: matches!(tree_group_owner1623(&mut slot,&spec,&mut
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.093s EXIT=101

c1626-build-query.log
error[E0282]: type annotations needed
PROCESS_GROUP_RSS_SAMPLED_PEAK=833732608 ELAPSED=127.356s EXIT=101

c1627-build-query.log
error[E0282]: type annotations needed
PROCESS_GROUP_RSS_SAMPLED_PEAK=835694592 ELAPSED=122.909s EXIT=101

c1628-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3275907072 ELAPSED=199.034s EXIT=0

c1628-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3359297536 ELAPSED=112.760s EXIT=0

c1628-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 122.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99684352 ELAPSED=122.236s EXIT=0

c1628-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 35.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131661824 ELAPSED=35.741s EXIT=0

c1628-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 127.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=142471168 ELAPSED=127.846s EXIT=0

c1628-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 376.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416690176 ELAPSED=376.657s EXIT=0

c1628-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 13.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83927040 ELAPSED=13.260s EXIT=0

c1628-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 26.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78204928 ELAPSED=26.898s EXIT=0

c1628-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4222976 ELAPSED=0.091s EXIT=0

c1628-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1628-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3100672 ELAPSED=0.089s EXIT=0

c1628-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.087s EXIT=0

c1628-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23314432 ELAPSED=0.252s EXIT=0

c1628-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.78s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59404288 ELAPSED=0.846s EXIT=0

c1628-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 6.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67035136 ELAPSED=6.982s EXIT=0

c1628-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 6.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68009984 ELAPSED=6.652s EXIT=0

c1628-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=30380032 ELAPSED=0.740s EXIT=0

c1628-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1628-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.097s EXIT=0

c1628-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1628-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.085s EXIT=0

c1628-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 9.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=72916992 ELAPSED=9.855s EXIT=0

c1628-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62701568 ELAPSED=0.786s EXIT=0

c1628-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 36.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=128561152 ELAPSED=36.204s EXIT=0

c1629-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1363185664 ELAPSED=75.155s EXIT=0

c1629-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 15.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35381248 ELAPSED=16.060s EXIT=0

c1629-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 484 filtered out; finished in 34.93s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59928576 ELAPSED=34.959s EXIT=0

c1629-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 2.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21082112 ELAPSED=2.415s EXIT=0

c1629-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 7.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21893120 ELAPSED=7.167s EXIT=0

c1629-cont1334.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.082s EXIT=0

c1629-cont1618.log
test differential_program::ordered_occurrence1105::cont1618_grouped_join_keeps_exact_owner_after_raw_representative_and_mass_change ... CONT1618_GROUP_NATIVE_OWNER old_mass=2 new_mass=1 old_pages=240 exact_representative=true final_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1629-cont1624.log
test differential_program::ordered_occurrence1105::cont1624_projected_tree_roles_borrow_original_generation ... CONT1624_PROJECTED_ROLE exact_layout=344 same_predecessor_arrays=true one_short=true last_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1630-abba.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=41598976 ELAPSED=0.968s EXIT=0

c1630-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3188523008 ELAPSED=294.234s EXIT=0

c1631-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1366310912 ELAPSED=57.935s EXIT=0

c1631-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 18.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=34934784 ELAPSED=18.975s EXIT=0

c1631-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 49.57s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59686912 ELAPSED=49.601s EXIT=0

c1631-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 2.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20959232 ELAPSED=2.432s EXIT=0

c1631-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 9.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21647360 ELAPSED=9.416s EXIT=0

c1631-cont1624.log
test differential_program::ordered_occurrence1105::cont1624_projected_tree_roles_borrow_original_generation ... CONT1624_PROJECTED_ROLE exact_layout=344 same_predecessor_arrays=true one_short=true last_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1631-cont1631.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1632-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1365450752 ELAPSED=79.424s EXIT=0

c1632-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 24.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35631104 ELAPSED=24.284s EXIT=0

c1632-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 40.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60219392 ELAPSED=40.867s EXIT=0

c1632-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 2.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20754432 ELAPSED=2.761s EXIT=0

c1632-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 8.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21815296 ELAPSED=8.425s EXIT=0

c1632-cont1624.log
test differential_program::ordered_occurrence1105::cont1624_projected_tree_roles_borrow_original_generation ... CONT1624_PROJECTED_ROLE exact_layout=368 same_predecessor_arrays=true one_short=true last_drop=0 PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1632-cont1631.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1632-unit.log
test result: ok. 466 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 169.70s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=987365376 ELAPSED=231.958s EXIT=0

c1633-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3450093568 ELAPSED=124.942s EXIT=0

c1634-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3258826752 ELAPSED=379.509s EXIT=0

c1634-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2397487104 ELAPSED=155.186s EXIT=0

c1634-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 126.81s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99876864 ELAPSED=126.844s EXIT=0

c1634-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 31.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131649536 ELAPSED=31.833s EXIT=0

c1634-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 128.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146853888 ELAPSED=128.522s EXIT=0

c1634-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 322.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417284096 ELAPSED=322.289s EXIT=0

c1634-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 11.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81944576 ELAPSED=11.482s EXIT=0

c1634-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 22.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79097856 ELAPSED=22.373s EXIT=0

c1634-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1220608 ELAPSED=0.085s EXIT=0

c1634-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1634-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6807552 ELAPSED=0.086s EXIT=0

c1634-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1634-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24166400 ELAPSED=0.252s EXIT=0

c1634-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60084224 ELAPSED=0.414s EXIT=0

c1634-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 4.57s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67395584 ELAPSED=4.610s EXIT=0

c1634-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 5.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67788800 ELAPSED=5.023s EXIT=0

c1634-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25309184 ELAPSED=0.657s EXIT=0

c1634-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=14364672 ELAPSED=0.088s EXIT=0

c1634-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1875968 ELAPSED=0.087s EXIT=0

c1634-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1634-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=811008 ELAPSED=0.084s EXIT=0

c1634-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 9.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73699328 ELAPSED=9.311s EXIT=0

c1634-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 0.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63275008 ELAPSED=0.764s EXIT=0

c1634-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 175 filtered out; finished in 30.96s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129318912 ELAPSED=31.000s EXIT=0

c1635-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3271577600 ELAPSED=320.521s EXIT=0

c1635-fused.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=970752 ELAPSED=0.083s EXIT=0

c1636-build-query.log
error[E0599]: the method `lookup_comparison_bound1276` exists for reference `&AllocatedOrdMap1257<K, V, A>`, but its trait bounds were not satisfied
error[E0599]: the method `try_rank_before1336` exists for reference `&AllocatedOrdMap1257<K, V, A>`, but its trait bounds were not satisfied
PROCESS_GROUP_RSS_SAMPLED_PEAK=836972544 ELAPSED=44.810s EXIT=101

c1637-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1357459456 ELAPSED=59.147s EXIT=0

c1637-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 17.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35323904 ELAPSED=17.513s EXIT=0

c1637-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 485 filtered out; finished in 39.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59940864 ELAPSED=39.271s EXIT=0

c1637-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 3.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20881408 ELAPSED=3.062s EXIT=0

c1637-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 7.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21909504 ELAPSED=7.796s EXIT=0

c1637-cont1631.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1639-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1370537984 ELAPSED=58.121s EXIT=0

c1639-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 19.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35643392 ELAPSED=19.705s EXIT=0

c1639-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 486 filtered out; finished in 50.24s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59715584 ELAPSED=50.339s EXIT=0

c1639-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 2.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21291008 ELAPSED=2.014s EXIT=0

c1639-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 6.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21843968 ELAPSED=6.835s EXIT=0

c1639-cont1631.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1639-cont1639.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1640-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3276513280 ELAPSED=276.225s EXIT=0

c1640-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3186102272 ELAPSED=110.609s EXIT=0

c1640-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 123.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100708352 ELAPSED=123.578s EXIT=0

c1640-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 31.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133193728 ELAPSED=31.801s EXIT=0

c1640-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 139.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146661376 ELAPSED=139.640s EXIT=0

c1640-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 311.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417484800 ELAPSED=311.565s EXIT=0

c1640-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
assertion `left == right` failed
  left: 32
 right: 4
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69693440 ELAPSED=0.669s EXIT=101

c1640-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 22.81s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79417344 ELAPSED=22.833s EXIT=0

c1640-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4243456 ELAPSED=0.104s EXIT=0

c1640-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.085s EXIT=0

c1640-cont1472_placement_window_exact_requested_layout_one_short.log
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2912256 ELAPSED=0.095s EXIT=101

c1640-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1640-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24444928 ELAPSED=0.263s EXIT=0

c1640-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60059648 ELAPSED=0.658s EXIT=0

c1640-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 4.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68063232 ELAPSED=4.422s EXIT=0

c1640-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 6.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68005888 ELAPSED=6.583s EXIT=0

c1640-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=31055872 ELAPSED=0.751s EXIT=0

c1640-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1640-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.085s EXIT=0

c1640-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2691072 ELAPSED=0.086s EXIT=0

c1640-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=19312640 ELAPSED=0.100s EXIT=0

c1640-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 9.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74051584 ELAPSED=9.219s EXIT=0

c1640-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1640-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62500864 ELAPSED=0.706s EXIT=0

c1640-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 31.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130363392 ELAPSED=31.779s EXIT=0

c1640-persistent.log
test result: ok. 84 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=368984064 ELAPSED=33.205s EXIT=0

c1641-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3284844544 ELAPSED=239.204s EXIT=0

c1641-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3343327232 ELAPSED=112.135s EXIT=0

c1641-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 108.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100564992 ELAPSED=108.532s EXIT=0

c1641-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 28.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133005312 ELAPSED=28.749s EXIT=0

c1641-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 110.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147136512 ELAPSED=110.778s EXIT=0

c1641-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 323.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417480704 ELAPSED=323.897s EXIT=0

c1641-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
assertion `left == right` failed
  left: 32
 right: 4
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=70582272 ELAPSED=0.750s EXIT=101

c1641-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 20.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79118336 ELAPSED=20.456s EXIT=0

c1641-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2048000 ELAPSED=0.096s EXIT=0

c1641-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1641-cont1472_placement_window_exact_requested_layout_one_short.log
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5201920 ELAPSED=0.088s EXIT=101

c1641-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8798208 ELAPSED=0.086s EXIT=0

c1641-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24887296 ELAPSED=0.166s EXIT=0

c1641-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=61415424 ELAPSED=0.576s EXIT=0

c1641-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 4.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67502080 ELAPSED=4.695s EXIT=0

c1641-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 4.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69160960 ELAPSED=4.500s EXIT=0

c1641-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=27054080 ELAPSED=0.579s EXIT=0

c1641-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1130496 ELAPSED=0.085s EXIT=0

c1641-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.085s EXIT=0

c1641-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.091s EXIT=0

c1641-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.084s EXIT=0

c1641-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 7.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74924032 ELAPSED=7.321s EXIT=0

c1641-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1641-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63696896 ELAPSED=0.503s EXIT=0

c1641-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 29.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131035136 ELAPSED=29.177s EXIT=0

c1641-profile17-cont1251_building_exact_single_flight_matrix.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
assertion `left == right` failed
  left: 32
 right: 4
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68706304 ELAPSED=0.564s EXIT=101

c1641-profile17-cont1273_mixed_query_history_rolling.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
CONT1621_NATIVE_ROSTER inherited=0 changed=2 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=2 roster=2
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 20.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79663104 ELAPSED=20.156s EXIT=0

c1641-unit.log
test result: ok. 467 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 154.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1377296384 ELAPSED=225.391s EXIT=0

c1642-persistent.log
test result: ok. 85 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 17.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=359215104 ELAPSED=25.795s EXIT=0

c1643-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1368305664 ELAPSED=65.333s EXIT=0

c1643-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 8.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22429696 ELAPSED=8.875s EXIT=0

c1643-cont1262.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1643-cont1505.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1643-cont1575.log
test differential_program::ordered_occurrence1105::cont1575_empty_left_join_sweeps_each_final_pair_once ... CONT1575_NATIVE_JOIN pairs=3 old_probes=30 new_probes=28 old_layout=13424 new_layout=13056 fifo=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1643-cont1639.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1644-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1382064128 ELAPSED=82.388s EXIT=0

c1644-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 6.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21938176 ELAPSED=6.764s EXIT=0

c1644-cont1262.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1644-cont1505.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1644-cont1575.log
test differential_program::ordered_occurrence1105::cont1575_empty_left_join_sweeps_each_final_pair_once ... CONT1575_NATIVE_JOIN pairs=3 old_probes=30 new_probes=28 old_layout=13424 new_layout=13056 fifo=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1644-cont1639.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1644-cont1644.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1645-abba.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 0.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=41197568 ELAPSED=0.485s EXIT=0

c1645-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3284840448 ELAPSED=196.853s EXIT=0

c1645-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3553239040 ELAPSED=115.532s EXIT=0

c1645-factor17.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 13.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80314368 ELAPSED=13.154s EXIT=0

c1646-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3292311552 ELAPSED=377.616s EXIT=0

c1646-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3348492288 ELAPSED=104.596s EXIT=0

c1646-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 100.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100298752 ELAPSED=100.906s EXIT=0

c1646-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 26.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131330048 ELAPSED=26.476s EXIT=0

c1646-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 115.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146259968 ELAPSED=115.411s EXIT=0

c1646-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 345.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=417861632 ELAPSED=345.310s EXIT=0

c1646-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 9.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84152320 ELAPSED=9.106s EXIT=0

c1646-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 18.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78843904 ELAPSED=18.637s EXIT=0

c1646-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2928640 ELAPSED=0.090s EXIT=0

c1646-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.087s EXIT=0

c1646-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.084s EXIT=0

c1646-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=983040 ELAPSED=0.094s EXIT=0

c1646-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22470656 ELAPSED=0.170s EXIT=0

c1646-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 1.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59686912 ELAPSED=1.024s EXIT=0

c1646-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 5.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67588096 ELAPSED=5.275s EXIT=0

c1646-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 4.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67510272 ELAPSED=4.965s EXIT=0

c1646-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=37953536 ELAPSED=0.784s EXIT=0

c1646-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2674688 ELAPSED=0.091s EXIT=0

c1646-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2129920 ELAPSED=0.089s EXIT=0

c1646-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1908736 ELAPSED=0.086s EXIT=0

c1646-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=11046912 ELAPSED=0.087s EXIT=0

c1646-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 8.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73232384 ELAPSED=8.699s EXIT=0

c1646-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.085s EXIT=0

c1646-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62865408 ELAPSED=0.577s EXIT=0

c1646-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 25.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129626112 ELAPSED=25.911s EXIT=0

c1646-unit.log
test result: ok. 467 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 159.47s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1368825856 ELAPSED=261.917s EXIT=0

c1647-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3477495808 ELAPSED=114.030s EXIT=0

c1648-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1359876096 ELAPSED=68.404s EXIT=0

c1648-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 21.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35745792 ELAPSED=21.420s EXIT=0

c1648-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 33.63s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60129280 ELAPSED=33.727s EXIT=0

c1648-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 2.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21131264 ELAPSED=2.182s EXIT=0

c1648-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 7.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22167552 ELAPSED=7.897s EXIT=0

c1648-cont1639.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1648-cont1648.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1649-build-query.log
PROCESS_GROUP_RSS_SAMPLED_PEAK=1370001408 ELAPSED=56.698s EXIT=0

c1649-cont1216.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 16.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=35459072 ELAPSED=16.882s EXIT=0

c1649-cont1220.log
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 487 filtered out; finished in 33.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60362752 ELAPSED=33.595s EXIT=0

c1649-cont1231.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 2.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=21233664 ELAPSED=2.516s EXIT=0

c1649-cont1246.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 15.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22482944 ELAPSED=15.669s EXIT=0

c1649-cont1639.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1649-cont1648.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 488 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1650-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3276513280 ELAPSED=227.695s EXIT=0

c1650-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3460726784 ELAPSED=106.030s EXIT=0

c1650-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 105.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99246080 ELAPSED=105.903s EXIT=0

c1650-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 178 filtered out; finished in 30.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130985984 ELAPSED=30.748s EXIT=0

c1650-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 120.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=149311488 ELAPSED=120.506s EXIT=0

c1650-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 340.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416796672 ELAPSED=340.630s EXIT=0

c1650-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 11.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81412096 ELAPSED=11.250s EXIT=0

c1650-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 22.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78516224 ELAPSED=22.388s EXIT=0

c1650-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1515520 ELAPSED=0.086s EXIT=0

c1650-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1650-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2834432 ELAPSED=0.098s EXIT=0

c1650-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.097s EXIT=0

c1650-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22675456 ELAPSED=0.172s EXIT=0

c1650-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60125184 ELAPSED=0.497s EXIT=0

c1650-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 5.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67629056 ELAPSED=5.283s EXIT=0

c1650-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 4.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67883008 ELAPSED=4.820s EXIT=0

c1650-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28811264 ELAPSED=0.572s EXIT=0

c1650-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=983040 ELAPSED=0.086s EXIT=0

c1650-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.090s EXIT=0

c1650-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4173824 ELAPSED=0.086s EXIT=0

c1650-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2273280 ELAPSED=0.090s EXIT=0

c1650-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 9.36s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73723904 ELAPSED=9.421s EXIT=0

c1650-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=536576 ELAPSED=0.089s EXIT=0

c1650-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 1.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62611456 ELAPSED=1.200s EXIT=0

c1650-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 176 filtered out; finished in 30.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129302528 ELAPSED=30.218s EXIT=0

c1650-unit.log
test result: ok. 469 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 155.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1367760896 ELAPSED=219.945s EXIT=0

c1651-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3281932288 ELAPSED=235.211s EXIT=0

c1651-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3292164096 ELAPSED=123.397s EXIT=0

c1651-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 106.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98504704 ELAPSED=106.203s EXIT=0

c1651-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 31.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131592192 ELAPSED=31.789s EXIT=0

c1651-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 125.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144801792 ELAPSED=125.455s EXIT=0

c1651-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 303.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=418066432 ELAPSED=303.419s EXIT=0

c1651-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 12.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84275200 ELAPSED=12.343s EXIT=0

c1651-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 23.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79720448 ELAPSED=23.821s EXIT=0

c1651-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6909952 ELAPSED=0.115s EXIT=0

c1651-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=827392 ELAPSED=0.090s EXIT=0

c1651-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.091s EXIT=0

c1651-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20561920 ELAPSED=0.096s EXIT=0

c1651-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23371776 ELAPSED=0.370s EXIT=0

c1651-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60182528 ELAPSED=0.508s EXIT=0

c1651-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 5.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67907584 ELAPSED=5.297s EXIT=0

c1651-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 5.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68079616 ELAPSED=5.500s EXIT=0

c1651-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25608192 ELAPSED=0.934s EXIT=0

c1651-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.123s EXIT=0

c1651-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22175744 ELAPSED=0.180s EXIT=0

c1651-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5173248 ELAPSED=0.102s EXIT=0

c1651-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=31580160 ELAPSED=0.182s EXIT=0

c1651-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 10.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73396224 ELAPSED=10.860s EXIT=0

c1651-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=434176 ELAPSED=0.089s EXIT=0

c1651-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62926848 ELAPSED=0.664s EXIT=0

c1651-factor17.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 11.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79831040 ELAPSED=11.771s EXIT=0

c1651-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 32.24s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129290240 ELAPSED=32.291s EXIT=0

c1652-check.log
error[E0425]: cannot find type `Value` in this scope
error[E0425]: cannot find type `Value` in this scope
PROCESS_GROUP_RSS_SAMPLED_PEAK=2400653312 ELAPSED=97.394s EXIT=101

c1653-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3224317952 ELAPSED=105.919s EXIT=0

c1654-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3287187456 ELAPSED=204.411s EXIT=0

c1654-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3158257664 ELAPSED=109.351s EXIT=0

c1654-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 109.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98557952 ELAPSED=109.044s EXIT=0

c1654-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 25.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131158016 ELAPSED=25.261s EXIT=0

c1654-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 126.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=149557248 ELAPSED=126.631s EXIT=0

c1654-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 333.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=416960512 ELAPSED=333.980s EXIT=0

c1654-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 9.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83070976 ELAPSED=9.252s EXIT=0

c1654-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 16.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78970880 ELAPSED=16.887s EXIT=0

c1654-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.082s EXIT=0

c1654-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2273280 ELAPSED=0.092s EXIT=0

c1654-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1519616 ELAPSED=0.094s EXIT=0

c1654-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.095s EXIT=0

c1654-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24084480 ELAPSED=0.256s EXIT=0

c1654-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59899904 ELAPSED=0.420s EXIT=0

c1654-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 4.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67457024 ELAPSED=4.223s EXIT=0

c1654-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 4.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67530752 ELAPSED=4.522s EXIT=0

c1654-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25407488 ELAPSED=0.745s EXIT=0

c1654-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3497984 ELAPSED=0.091s EXIT=0

c1654-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1085440 ELAPSED=0.086s EXIT=0

c1654-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1654-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.083s EXIT=0

c1654-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 7.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73437184 ELAPSED=7.443s EXIT=0

c1654-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=323584 ELAPSED=0.082s EXIT=0

c1654-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1654-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.83s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62492672 ELAPSED=0.866s EXIT=0

c1654-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 25.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129040384 ELAPSED=25.634s EXIT=0

c1655-check.log
error[E0277]: a value of type `AllocatedOrdMap1257<StableRowHandle, PhysicalRowId, _>` cannot be built from an iterator over elements of type `(StableRowHandle, PhysicalRowId)`
error[E0599]: no method named `append_disjoint_sorted_suffix` found for struct `AllocatedOrdMap1257<StableRowHandle, PhysicalRowId, _>` in the current scope
error[E0308]: mismatched types
error[E0277]: a value of type `AllocatedOrdMap1257<StableRowHandle, PhysicalRowId, _>` cannot be built from an iterator over elements of type `(kernel_types::StableRowHandle, PhysicalRowId)`
error[E0599]: no method named `append_disjoint_sorted_suffix` found for struct `AllocatedOrdMap1257<StableRowHandle, PhysicalRowId, _>` in the current scope
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=2408472576 ELAPSED=92.643s EXIT=101

c1656-check.log
error[E0061]: this function takes 3 arguments but 2 arguments were supplied
647 |     mut left: Link<K,V,A>,
648 |     mut right:Link<K,V,A>,alloc:&A,
PROCESS_GROUP_RSS_SAMPLED_PEAK=421212160 ELAPSED=6.613s EXIT=101

c1657-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3319099392 ELAPSED=122.935s EXIT=0

c1658-persistent.log
test result: ok. 86 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.15s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=370900992 ELAPSED=20.799s EXIT=0

c1659-check.log
error[E0061]: this function takes 7 arguments but 6 arguments were supplied
PROCESS_GROUP_RSS_SAMPLED_PEAK=2399035392 ELAPSED=85.765s EXIT=101

c1660-check.log
error[E0425]: cannot find type `StableRowHandle` in this scope
error[E0425]: cannot find type `StableRowHandle` in this scope
error[E0603]: module `ordered_occurrence1105` is private
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=773939200 ELAPSED=13.347s EXIT=101

c1661-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3299467264 ELAPSED=224.036s EXIT=0

c1661-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3588775936 ELAPSED=102.123s EXIT=0

c1661-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 110.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98672640 ELAPSED=110.666s EXIT=0

c1661-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 30.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131358720 ELAPSED=30.633s EXIT=0

c1661-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 119.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=150646784 ELAPSED=119.592s EXIT=0

c1661-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 328.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=357130240 ELAPSED=329.012s EXIT=0

c1661-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
assertion `left == right` failed: bootstrap graphs are gone; labels and exactly the two new B1 tuples remain
  left: 514344
 right: 480688
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69668864 ELAPSED=0.839s EXIT=101

c1661-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 21.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79454208 ELAPSED=21.713s EXIT=0

c1661-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=655360 ELAPSED=0.092s EXIT=0

c1661-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2539520 ELAPSED=0.087s EXIT=0

c1661-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6926336 ELAPSED=0.088s EXIT=0

c1661-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1661-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23355392 ELAPSED=0.169s EXIT=0

c1661-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.48s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59715584 ELAPSED=0.503s EXIT=0

c1661-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 4.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67940352 ELAPSED=4.792s EXIT=0

c1661-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 4.61s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67309568 ELAPSED=4.688s EXIT=0

c1661-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=29130752 ELAPSED=0.823s EXIT=0

c1661-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1661-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7446528 ELAPSED=0.085s EXIT=0

c1661-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1661-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1220608 ELAPSED=0.083s EXIT=0

c1661-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 8.56s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74481664 ELAPSED=8.636s EXIT=0

c1661-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1661-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1661-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63422464 ELAPSED=0.490s EXIT=0

c1661-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 31.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129351680 ELAPSED=31.182s EXIT=0

c1661-lower.log
test result: ok. 86 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.99s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 470 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 53.44s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1378004992 ELAPSED=171.856s EXIT=0

c1663-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3402719232 ELAPSED=110.920s EXIT=0

c1664-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3585028096 ELAPSED=127.927s EXIT=0

c1665-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3297193984 ELAPSED=241.585s EXIT=0

c1665-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3303538688 ELAPSED=157.411s EXIT=0

c1665-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 115.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99037184 ELAPSED=115.664s EXIT=0

c1665-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 30.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131526656 ELAPSED=30.766s EXIT=0

c1665-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 123.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=150708224 ELAPSED=123.153s EXIT=0

c1665-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 369.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=353239040 ELAPSED=369.394s EXIT=0

c1665-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 12.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83959808 ELAPSED=12.225s EXIT=0

c1665-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 21.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79024128 ELAPSED=21.935s EXIT=0

c1665-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2285568 ELAPSED=0.130s EXIT=0

c1665-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6127616 ELAPSED=0.091s EXIT=0

c1665-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.117s EXIT=0

c1665-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6262784 ELAPSED=0.351s EXIT=0

c1665-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23531520 ELAPSED=0.820s EXIT=0

c1665-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 2.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60059648 ELAPSED=2.055s EXIT=0

c1665-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 6.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67575808 ELAPSED=6.803s EXIT=0

c1665-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 6.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68026368 ELAPSED=7.084s EXIT=0

c1665-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 1.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=36253696 ELAPSED=1.610s EXIT=0

c1665-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23814144 ELAPSED=0.491s EXIT=0

c1665-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4149248 ELAPSED=0.090s EXIT=0

c1665-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.095s EXIT=0

c1665-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=36782080 ELAPSED=0.418s EXIT=0

c1665-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 10.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73568256 ELAPSED=10.821s EXIT=0

c1665-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1665-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1665-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62828544 ELAPSED=0.491s EXIT=0

c1665-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 29.46s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130002944 ELAPSED=29.591s EXIT=0

c1665-lower.log
test result: ok. 86 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.75s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 470 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 49.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1368653824 ELAPSED=185.683s EXIT=0

c1666-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3457003520 ELAPSED=198.869s EXIT=0

c1667-check.log
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `SemanticContext` with `std::sync::Arc<SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `kernel_schema::SemanticContext` with `std::sync::Arc<kernel_schema::SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `kernel_schema::SemanticContext` with `std::sync::Arc<kernel_schema::SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=2405003264 ELAPSED=151.441s EXIT=101

c1668-check.log
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `SemanticContext` with `std::sync::Arc<SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `kernel_schema::SemanticContext` with `std::sync::Arc<kernel_schema::SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0277]: can't compare `kernel_schema::SemanticContext` with `std::sync::Arc<kernel_schema::SemanticContext>`
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=2407714816 ELAPSED=213.670s EXIT=101

c1669-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3279749120 ELAPSED=207.251s EXIT=0

c1669-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3537330176 ELAPSED=127.775s EXIT=0

c1669-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 111.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99020800 ELAPSED=111.251s EXIT=0

c1669-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 42.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133431296 ELAPSED=42.182s EXIT=0

c1669-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 156.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=145747968 ELAPSED=156.220s EXIT=0

c1669-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 357.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=419332096 ELAPSED=357.239s EXIT=0

c1669-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 14.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84996096 ELAPSED=15.049s EXIT=0

c1669-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 31.81s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80236544 ELAPSED=31.891s EXIT=0

c1669-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1669-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.084s EXIT=0

c1669-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8884224 ELAPSED=0.088s EXIT=0

c1669-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6115328 ELAPSED=0.089s EXIT=0

c1669-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23351296 ELAPSED=0.172s EXIT=0

c1669-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60698624 ELAPSED=0.575s EXIT=0

c1669-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 5.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68198400 ELAPSED=5.263s EXIT=0

c1669-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 6.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68935680 ELAPSED=6.921s EXIT=0

c1669-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.59s
PROCESS_GROUP_RSS_SAMPLED_PEAK=26640384 ELAPSED=0.667s EXIT=0

c1669-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8884224 ELAPSED=0.087s EXIT=0

c1669-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8687616 ELAPSED=0.094s EXIT=0

c1669-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.088s EXIT=0

c1669-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.090s EXIT=0

c1669-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 7.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74289152 ELAPSED=8.056s EXIT=0

c1669-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1236992 ELAPSED=0.089s EXIT=0

c1669-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 30.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80359424 ELAPSED=30.905s EXIT=0

c1669-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62529536 ELAPSED=0.489s EXIT=0

c1669-fence-profile.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 13.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81100800 ELAPSED=13.818s EXIT=0

c1669-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 39.93s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130555904 ELAPSED=39.972s EXIT=0

c1670-lower.log
test result: ok. 471 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 51.25s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1369755648 ELAPSED=158.788s EXIT=0

c1670-persistent.log
test result: ok. 87 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.18s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=376979456 ELAPSED=25.060s EXIT=0

c1671-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3292200960 ELAPSED=230.121s EXIT=0

c1671-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3437010944 ELAPSED=124.076s EXIT=0

c1671-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 121.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=97923072 ELAPSED=122.064s EXIT=0

c1671-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 37.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133095424 ELAPSED=37.447s EXIT=0

c1671-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 139.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=143036416 ELAPSED=139.420s EXIT=0

c1671-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 344.61s
PROCESS_GROUP_RSS_SAMPLED_PEAK=367775744 ELAPSED=344.688s EXIT=0

c1671-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 13.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83460096 ELAPSED=13.362s EXIT=0

c1671-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 26.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79376384 ELAPSED=26.390s EXIT=0

c1671-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1781760 ELAPSED=0.087s EXIT=0

c1671-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3743744 ELAPSED=0.089s EXIT=0

c1671-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.085s EXIT=0

c1671-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8867840 ELAPSED=0.091s EXIT=0

c1671-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22949888 ELAPSED=0.173s EXIT=0

c1671-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=59965440 ELAPSED=0.584s EXIT=0

c1671-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 5.50s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68108288 ELAPSED=5.552s EXIT=0

c1671-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 6.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68632576 ELAPSED=6.812s EXIT=0

c1671-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=42528768 ELAPSED=0.902s EXIT=0

c1671-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1986560 ELAPSED=0.089s EXIT=0

c1671-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.089s EXIT=0

c1671-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1671-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.090s EXIT=0

c1671-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 11.27s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73633792 ELAPSED=11.311s EXIT=0

c1671-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.083s EXIT=0

c1671-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.082s EXIT=0

c1671-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 1.13s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62906368 ELAPSED=1.201s EXIT=0

c1671-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 36.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=129585152 ELAPSED=36.955s EXIT=0

c1672-persistent.log
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=228433920 ELAPSED=12.274s EXIT=101

c1673-persistent.log
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.71s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=380243968 ELAPSED=25.948s EXIT=0

c1674-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3298435072 ELAPSED=251.705s EXIT=0

c1674-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3534729216 ELAPSED=125.235s EXIT=0

c1674-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 127.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98930688 ELAPSED=127.218s EXIT=0

c1674-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 35.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133623808 ELAPSED=35.746s EXIT=0

c1674-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 142.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146677760 ELAPSED=143.052s EXIT=0

c1674-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 341.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=358371328 ELAPSED=341.104s EXIT=0

c1674-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 10.98s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83566592 ELAPSED=11.088s EXIT=0

c1674-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 25.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79577088 ELAPSED=25.496s EXIT=0

c1674-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1674-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.094s EXIT=0

c1674-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1236992 ELAPSED=0.091s EXIT=0

c1674-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.083s EXIT=0

c1674-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=22745088 ELAPSED=0.249s EXIT=0

c1674-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60882944 ELAPSED=1.035s EXIT=0

c1674-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 5.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67964928 ELAPSED=5.812s EXIT=0

c1674-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 5.87s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68698112 ELAPSED=5.916s EXIT=0

c1674-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 1.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=33861632 ELAPSED=1.189s EXIT=0

c1674-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=15040512 ELAPSED=0.095s EXIT=0

c1674-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3043328 ELAPSED=0.087s EXIT=0

c1674-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4071424 ELAPSED=0.086s EXIT=0

c1674-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1674-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 5.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74084352 ELAPSED=5.664s EXIT=0

c1674-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1674-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 18.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80793600 ELAPSED=18.287s EXIT=0

c1674-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1674-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 26.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80662528 ELAPSED=26.339s EXIT=0

c1674-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63557632 ELAPSED=0.407s EXIT=0

c1674-fence-profile.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 11.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80740352 ELAPSED=11.801s EXIT=0

c1674-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 35.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130584576 ELAPSED=35.490s EXIT=0

c1674-lower.log
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.36s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 471 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 51.49s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1376866304 ELAPSED=211.548s EXIT=0

c1675-check.log
error[E0658]: use of unstable library feature `allocator_ext`
PROCESS_GROUP_RSS_SAMPLED_PEAK=743030784 ELAPSED=20.654s EXIT=101

c1676-fused-class.log
error[E0658]: use of unstable library feature `allocator_ext`
PROCESS_GROUP_RSS_SAMPLED_PEAK=833409024 ELAPSED=38.306s EXIT=101

c1677-fused-class.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 492 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1384464384 ELAPSED=89.702s EXIT=0

c1678-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3290943488 ELAPSED=249.408s EXIT=0

c1678-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3325161472 ELAPSED=102.463s EXIT=0

c1678-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 122.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99151872 ELAPSED=122.244s EXIT=0

c1678-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 33.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132251648 ELAPSED=33.594s EXIT=0

c1678-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 131.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=153120768 ELAPSED=131.969s EXIT=0

c1678-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 327.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=386277376 ELAPSED=327.606s EXIT=0

c1678-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 11.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83644416 ELAPSED=11.931s EXIT=0

c1678-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 23.70s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79609856 ELAPSED=23.776s EXIT=0

c1678-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8855552 ELAPSED=0.090s EXIT=0

c1678-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1678-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1678-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2904064 ELAPSED=0.094s EXIT=0

c1678-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24788992 ELAPSED=0.377s EXIT=0

c1678-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 1.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60686336 ELAPSED=1.144s EXIT=0

c1678-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 5.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68104192 ELAPSED=6.029s EXIT=0

c1678-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 5.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68243456 ELAPSED=5.464s EXIT=0

c1678-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 1.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=37462016 ELAPSED=1.427s EXIT=0

c1678-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.085s EXIT=0

c1678-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5025792 ELAPSED=0.092s EXIT=0

c1678-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1678-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1678-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 6.22s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74407936 ELAPSED=6.238s EXIT=0

c1678-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=544768 ELAPSED=0.083s EXIT=0

c1678-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 18.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80715776 ELAPSED=18.843s EXIT=0

c1678-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=966656 ELAPSED=0.082s EXIT=0

c1678-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 23.99s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81076224 ELAPSED=24.057s EXIT=0

c1678-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63275008 ELAPSED=0.326s EXIT=0

c1678-fence-profile.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 14.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80936960 ELAPSED=14.064s EXIT=0

c1678-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 32.85s
PROCESS_GROUP_RSS_SAMPLED_PEAK=130826240 ELAPSED=32.880s EXIT=0

c1678-lower.log
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.23s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 472 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 48.76s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1384792064 ELAPSED=178.322s EXIT=0

c1679-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3385225216 ELAPSED=122.816s EXIT=0

c1680-persistent.log
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.18s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=377298944 ELAPSED=24.112s EXIT=0

c1681-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3043610624 ELAPSED=96.779s EXIT=0

c1682-check.log
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=745271296 ELAPSED=22.078s EXIT=101

c1683-check.log
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=743669760 ELAPSED=18.112s EXIT=101

c1684-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3284193280 ELAPSED=246.799s EXIT=0

c1684-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3585294336 ELAPSED=118.413s EXIT=0

c1684-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 126.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99495936 ELAPSED=126.957s EXIT=0

c1684-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 181 filtered out; finished in 41.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132386816 ELAPSED=41.449s EXIT=0

c1684-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 132.62s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144420864 ELAPSED=132.699s EXIT=0

c1684-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 333.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=357285888 ELAPSED=333.465s EXIT=0

c1684-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 15.11s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84709376 ELAPSED=15.234s EXIT=0

c1684-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 31.15s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79765504 ELAPSED=31.194s EXIT=0

c1684-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3072000 ELAPSED=0.098s EXIT=0

c1684-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1684-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3661824 ELAPSED=0.098s EXIT=0

c1684-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7520256 ELAPSED=0.107s EXIT=0

c1684-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23986176 ELAPSED=0.339s EXIT=0

c1684-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.65s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60272640 ELAPSED=0.776s EXIT=0

c1684-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 6.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68460544 ELAPSED=6.339s EXIT=0

c1684-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 8.94s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69529600 ELAPSED=9.022s EXIT=0

c1684-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 1.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=29667328 ELAPSED=1.651s EXIT=0

c1684-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.091s EXIT=0

c1684-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4976640 ELAPSED=0.101s EXIT=0

c1684-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=20836352 ELAPSED=0.290s EXIT=0

c1684-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1684-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 6.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74498048 ELAPSED=6.085s EXIT=0

c1684-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1684-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 15.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81129472 ELAPSED=15.893s EXIT=0

c1684-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1684-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 33.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81113088 ELAPSED=33.802s EXIT=0

c1684-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 183 filtered out; finished in 0.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=62869504 ELAPSED=0.403s EXIT=0

c1684-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 179 filtered out; finished in 38.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131256320 ELAPSED=38.193s EXIT=0

c1684-lower.log
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.84s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 472 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 63.51s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1401348096 ELAPSED=201.864s EXIT=0

c1685-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3274227712 ELAPSED=388.605s EXIT=0

c1685-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3477225472 ELAPSED=177.315s EXIT=0

c1685-queued-fence.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 177 filtered out; finished in 20.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80830464 ELAPSED=20.793s EXIT=0

c1686-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3364503552 ELAPSED=145.020s EXIT=0

c1687-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3285057536 ELAPSED=112.853s EXIT=0

c1688-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3129081856 ELAPSED=110.309s EXIT=0

c1689-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3496824832 ELAPSED=128.108s EXIT=0

c1690-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=3545718784 ELAPSED=126.745s EXIT=101

c1691-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
error[E0308]: mismatched types
error[E0308]: mismatched types
error[E0308]: mismatched types
PROCESS_GROUP_RSS_SAMPLED_PEAK=3523829760 ELAPSED=108.434s EXIT=101

c1692-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3299794944 ELAPSED=236.239s EXIT=0

c1692-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1692-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=56799232 ELAPSED=0.165s EXIT=0

c1692-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3383078912 ELAPSED=160.607s EXIT=0

c1692-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 182 filtered out; finished in 112.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100851712 ELAPSED=112.979s EXIT=0

c1692-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 182 filtered out; finished in 36.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=135086080 ELAPSED=36.444s EXIT=0

c1692-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 159.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144252928 ELAPSED=159.295s EXIT=0

c1692-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 356.53s
PROCESS_GROUP_RSS_SAMPLED_PEAK=350937088 ELAPSED=356.768s EXIT=0

c1692-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 12.93s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83828736 ELAPSED=12.970s EXIT=0

c1692-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 26.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80060416 ELAPSED=26.929s EXIT=0

c1692-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7012352 ELAPSED=0.088s EXIT=0

c1692-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.085s EXIT=0

c1692-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.04s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1692-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5062656 ELAPSED=0.090s EXIT=0

c1692-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23023616 ELAPSED=0.165s EXIT=0

c1692-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.43s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60203008 ELAPSED=0.505s EXIT=0

c1692-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 7.35s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68800512 ELAPSED=7.409s EXIT=0

c1692-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 6.68s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68120576 ELAPSED=6.731s EXIT=0

c1692-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=37720064 ELAPSED=0.838s EXIT=0

c1692-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.086s EXIT=0

c1692-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5312512 ELAPSED=0.086s EXIT=0

c1692-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1692-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=733184 ELAPSED=0.084s EXIT=0

c1692-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 5.20s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74317824 ELAPSED=5.268s EXIT=0

c1692-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.087s EXIT=0

c1692-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 13.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81051648 ELAPSED=13.732s EXIT=0

c1692-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1692-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 15.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81252352 ELAPSED=15.977s EXIT=0

c1692-cont1685_real_writers_queue_during_closed_fence_and_reform.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 28.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81739776 ELAPSED=28.708s EXIT=0

c1692-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 0.29s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63119360 ELAPSED=0.325s EXIT=0

c1692-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 1.81s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80502784 ELAPSED=1.921s EXIT=0

c1692-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 180 filtered out; finished in 35.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131256320 ELAPSED=35.611s EXIT=0

c1692-lower.log
test result: ok. 38 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.84s
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.29s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 473 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 42.91s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1405218816 ELAPSED=173.918s EXIT=0

c1692-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1713442816 ELAPSED=259.076s EXIT=0

c1692-semantic-pin.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1717600256 ELAPSED=139.691s EXIT=0

c1693-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3000639488 ELAPSED=154.170s EXIT=0

c1694-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3305873408 ELAPSED=252.067s EXIT=0

c1694-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1694-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1694-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3023179776 ELAPSED=111.455s EXIT=0

c1694-closed-io.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 21.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81678336 ELAPSED=21.928s EXIT=0

c1694-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 130.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99602432 ELAPSED=130.173s EXIT=0

c1694-cont1104_filter_lease_staging_wal_crash_all_profiles.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 13.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132313088 ELAPSED=13.349s EXIT=0

c1694-cont1116_pointwise_payload_revokes_or_parks.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 2.88s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73240576 ELAPSED=2.899s EXIT=0

c1694-cont1116_variable_pointwise_lease.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 1.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=65564672 ELAPSED=1.307s EXIT=0

c1694-cont1117_live_reference_query_order_and_cold_recovery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 21.86s
PROCESS_GROUP_RSS_SAMPLED_PEAK=66924544 ELAPSED=21.908s EXIT=0

c1694-cont1118_live_lifecycle_query_lease.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 31.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68247552 ELAPSED=31.574s EXIT=0

c1694-cont1224_epoch_group_lease_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 1.57s
PROCESS_GROUP_RSS_SAMPLED_PEAK=65789952 ELAPSED=1.611s EXIT=0

c1694-cont1224_epoch_group_suffix_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.44s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67887104 ELAPSED=0.484s EXIT=0

c1694-cont1231_aggregate_query_forest_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 1.74s
PROCESS_GROUP_RSS_SAMPLED_PEAK=98308096 ELAPSED=1.794s EXIT=0

c1694-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 38.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=134021120 ELAPSED=38.450s EXIT=0

c1694-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 134.71s
PROCESS_GROUP_RSS_SAMPLED_PEAK=147927040 ELAPSED=134.787s EXIT=0

c1694-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 311.78s
PROCESS_GROUP_RSS_SAMPLED_PEAK=354938880 ELAPSED=311.858s EXIT=0

c1694-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 11.55s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83877888 ELAPSED=11.612s EXIT=0

c1694-cont1252_shared_preview_pressure_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 4.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78843904 ELAPSED=4.798s EXIT=0

c1694-cont1267_pinned_retry_suffix_does_not_hold_writer_turn.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 4.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79040512 ELAPSED=4.816s EXIT=0

c1694-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 26.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80109568 ELAPSED=26.410s EXIT=0

c1694-cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1694-cont1377_native_physical_cold_staging_same_wire_and_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1694-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.093s EXIT=0

c1694-cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.087s EXIT=0

c1694-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1694-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2281472 ELAPSED=0.085s EXIT=0

c1694-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=12955648 ELAPSED=0.100s EXIT=0

c1694-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.17s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23756800 ELAPSED=0.250s EXIT=0

c1694-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60661760 ELAPSED=0.582s EXIT=0

c1694-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 6.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68513792 ELAPSED=6.273s EXIT=0

c1694-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 6.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68747264 ELAPSED=6.336s EXIT=0

c1694-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.58s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25645056 ELAPSED=0.663s EXIT=0

c1694-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.090s EXIT=0

c1694-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5799936 ELAPSED=0.090s EXIT=0

c1694-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1694-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=843776 ELAPSED=0.083s EXIT=0

c1694-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 7.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74797056 ELAPSED=7.198s EXIT=0

c1694-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.091s EXIT=0

c1694-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 18.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81444864 ELAPSED=18.807s EXIT=0

c1694-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=4124672 ELAPSED=0.090s EXIT=0

c1694-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 19.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81211392 ELAPSED=19.025s EXIT=0

c1694-cont1685_real_writers_queue_during_closed_fence_and_reform.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 28.28s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81649664 ELAPSED=28.364s EXIT=0

c1694-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.66s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63090688 ELAPSED=0.672s EXIT=0

c1694-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 1.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80449536 ELAPSED=1.497s EXIT=0

c1694-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 182 filtered out; finished in 36.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131989504 ELAPSED=36.596s EXIT=0

c1694-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1724272640 ELAPSED=113.298s EXIT=0

c1694-semantic-pin.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1695-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3313971200 ELAPSED=186.002s EXIT=0

c1695-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1695-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=27799552 ELAPSED=0.164s EXIT=0

c1695-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3202129920 ELAPSED=110.092s EXIT=0

c1695-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 114.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=99123200 ELAPSED=114.170s EXIT=0

c1695-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 30.18s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132923392 ELAPSED=30.281s EXIT=0

c1695-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 121.30s
PROCESS_GROUP_RSS_SAMPLED_PEAK=146993152 ELAPSED=121.343s EXIT=0

c1695-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 299.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=364826624 ELAPSED=299.586s EXIT=0

c1695-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 9.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83161088 ELAPSED=9.994s EXIT=0

c1695-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 19.48s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81088512 ELAPSED=19.581s EXIT=0

c1695-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3670016 ELAPSED=0.086s EXIT=0

c1695-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1695-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2572288 ELAPSED=0.130s EXIT=0

c1695-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=2940928 ELAPSED=0.148s EXIT=0

c1695-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.19s
PROCESS_GROUP_RSS_SAMPLED_PEAK=24219648 ELAPSED=0.255s EXIT=0

c1695-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=61272064 ELAPSED=0.733s EXIT=0

c1695-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 4.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68747264 ELAPSED=4.998s EXIT=0

c1695-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 4.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69677056 ELAPSED=5.018s EXIT=0

c1695-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=26427392 ELAPSED=0.803s EXIT=0

c1695-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.089s EXIT=0

c1695-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=815104 ELAPSED=0.146s EXIT=0

c1695-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=8802304 ELAPSED=0.133s EXIT=0

c1695-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=831488 ELAPSED=0.082s EXIT=0

c1695-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 5.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=75145216 ELAPSED=5.276s EXIT=0

c1695-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.084s EXIT=0

c1695-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 15.27s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81985536 ELAPSED=15.346s EXIT=0

c1695-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1695-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 16.25s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82153472 ELAPSED=16.313s EXIT=0

c1695-cont1685_real_writers_queue_during_closed_fence_and_reform.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 23.45s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81362944 ELAPSED=23.538s EXIT=0

c1695-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 0.52s
PROCESS_GROUP_RSS_SAMPLED_PEAK=64454656 ELAPSED=0.567s EXIT=0

c1695-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 1.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81018880 ELAPSED=2.096s EXIT=0

c1695-directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1724657664 ELAPSED=160.868s EXIT=0

c1695-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 182 filtered out; finished in 30.08s
PROCESS_GROUP_RSS_SAMPLED_PEAK=132104192 ELAPSED=30.104s EXIT=0

c1695-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1725521920 ELAPSED=140.562s EXIT=0

c1695-semantic-pin.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 744 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1696-check.log
error[E0425]: cannot find function `exact_archived_query_fifo1696` in this scope
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2408280064 ELAPSED=78.107s EXIT=101

c1697-check.log
error[E0425]: cannot find function `exact_archived_query_fifo1696` in this scope
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2409611264 ELAPSED=80.554s EXIT=101

c1698-check.log
error[E0599]: no method named `matches_archived_raw_row1696` found for reference `&std::sync::Arc<direct_relation_root::DirectRelationRoot>` in the current scope
error[E0425]: cannot find function `exact_archived_query_fifo1696` in this scope
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=2409365504 ELAPSED=79.968s EXIT=101

c1698-lower.log
test result: ok. 39 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.95s
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.14s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 473 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 45.97s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
error[E0463]: can't find crate for `kernel_identity`
error[E0463]: can't find crate for `kernel_persistent`
error[E0463]: can't find crate for `kernel_lifecycle`
PROCESS_GROUP_RSS_SAMPLED_PEAK=1396813824 ELAPSED=169.361s EXIT=1

c1699-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3302002688 ELAPSED=207.168s EXIT=0

c1699-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.082s EXIT=0

c1699-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28311552 ELAPSED=52.978s EXIT=0

c1699-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3034079232 ELAPSED=107.991s EXIT=0

c1699-closed-io.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 13.42s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83910656 ELAPSED=13.491s EXIT=0

c1699-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 148.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=101392384 ELAPSED=148.674s EXIT=0

c1699-cont1104_filter_lease_staging_wal_crash_all_profiles.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 11.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=141193216 ELAPSED=11.971s EXIT=0

c1699-cont1116_pointwise_payload_revokes_or_parks.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 3.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=72949760 ELAPSED=3.306s EXIT=0

c1699-cont1116_variable_pointwise_lease.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 3.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69562368 ELAPSED=3.394s EXIT=0

c1699-cont1117_live_reference_query_order_and_cold_recovery.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 20.34s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69648384 ELAPSED=20.398s EXIT=0

c1699-cont1118_live_lifecycle_query_lease.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 27.33s
PROCESS_GROUP_RSS_SAMPLED_PEAK=70787072 ELAPSED=27.357s EXIT=0

c1699-cont1224_epoch_group_lease_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 2.40s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68943872 ELAPSED=2.415s EXIT=0

c1699-cont1224_epoch_group_suffix_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=67551232 ELAPSED=0.735s EXIT=0

c1699-cont1231_aggregate_query_forest_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 1.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=97714176 ELAPSED=1.878s EXIT=0

c1699-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 58.12s
PROCESS_GROUP_RSS_SAMPLED_PEAK=133693440 ELAPSED=58.202s EXIT=0

c1699-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 159.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144711680 ELAPSED=159.605s EXIT=0

c1699-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 344.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=347414528 ELAPSED=344.778s EXIT=0

c1699-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 19.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82456576 ELAPSED=19.617s EXIT=0

c1699-cont1252_shared_preview_pressure_matrix.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 5.47s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78774272 ELAPSED=5.489s EXIT=0

c1699-cont1267_pinned_retry_suffix_does_not_hold_writer_turn.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 6.14s
PROCESS_GROUP_RSS_SAMPLED_PEAK=79814656 ELAPSED=6.209s EXIT=0

c1699-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 47.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80617472 ELAPSED=47.141s EXIT=0

c1699-cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.082s EXIT=0

c1699-cont1377_native_physical_cold_staging_same_wire_and_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.082s EXIT=0

c1699-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=675840 ELAPSED=0.087s EXIT=0

c1699-cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.03s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.082s EXIT=0

c1699-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=995328 ELAPSED=0.082s EXIT=0

c1699-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=5189632 ELAPSED=0.090s EXIT=0

c1699-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3051520 ELAPSED=0.107s EXIT=0

c1699-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.31s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23564288 ELAPSED=0.352s EXIT=0

c1699-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.97s
PROCESS_GROUP_RSS_SAMPLED_PEAK=60874752 ELAPSED=1.087s EXIT=0

c1699-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 8.90s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68583424 ELAPSED=8.925s EXIT=0

c1699-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 8.64s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69046272 ELAPSED=8.698s EXIT=0

c1699-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.84s
PROCESS_GROUP_RSS_SAMPLED_PEAK=25526272 ELAPSED=0.930s EXIT=0

c1699-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=14266368 ELAPSED=0.095s EXIT=0

c1699-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1253376 ELAPSED=0.126s EXIT=0

c1699-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1699-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.083s EXIT=0

c1699-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 4.89s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74715136 ELAPSED=4.915s EXIT=0

c1699-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=151552 ELAPSED=0.083s EXIT=0

c1699-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 15.23s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81637376 ELAPSED=15.275s EXIT=0

c1699-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.084s EXIT=0

c1699-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 17.38s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81227776 ELAPSED=17.463s EXIT=0

c1699-cont1685_real_writers_queue_during_closed_fence_and_reform.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 48.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=82042880 ELAPSED=48.521s EXIT=0

c1699-cont1696_archived_query_uses_exact_borrowed_fifo.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=413696 ELAPSED=0.090s EXIT=0

c1699-cont1697_nonrelation_proof_with_large_unaffected_state_and_real_fence.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 29.26s
PROCESS_GROUP_RSS_SAMPLED_PEAK=77660160 ELAPSED=29.531s EXIT=0

c1699-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.39s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63238144 ELAPSED=0.405s EXIT=0

c1699-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 1.51s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80543744 ELAPSED=1.623s EXIT=0

c1699-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 55.76s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131424256 ELAPSED=55.852s EXIT=0

c1699-lower-doc-retry.log
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1013731328 ELAPSED=105.919s EXIT=0

c1699-lower-runtime.log
test result: ok. 39 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.76s
test result: ok. 88 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.50s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 473 passed; 0 failed; 21 ignored; 0 measured; 0 filtered out; finished in 70.67s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1396494336 ELAPSED=143.069s EXIT=0

c1699-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.09s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1710804992 ELAPSED=114.532s EXIT=0

c1699-semantic-pin.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1700-build.log
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3312177152 ELAPSED=184.756s EXIT=0

c1700-capsule.log
test metadata::migration_program_codec::cont1612_native_migration_capsule_bound_stops_unopened_relation_roster ... CONT1612_CAPSULE_FLOOR n=4096 first_owner_unopened=true exact_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1700-causal.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.07s
PROCESS_GROUP_RSS_SAMPLED_PEAK=32055296 ELAPSED=0.255s EXIT=0

c1700-check.log
966 |     fn rank(&self,source:&TreeEndpoint1131,left:usize,bound:&[usize])->Option<u64>{
49 | fn cont1127_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
52 | fn cont1129_product_coordinates(root: &crate::DirectRelationSetRoot, left: SemanticId, right: SemanticId, query_index: usize, payloa...
PROCESS_GROUP_RSS_SAMPLED_PEAK=3112931328 ELAPSED=92.419s EXIT=0

c1700-closed-io.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 12.78s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84193280 ELAPSED=12.843s EXIT=0

c1700-compound.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 125.57s
PROCESS_GROUP_RSS_SAMPLED_PEAK=100749312 ELAPSED=125.643s EXIT=0

c1700-cont1116_pointwise_payload_revokes_or_parks.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 3.91s
PROCESS_GROUP_RSS_SAMPLED_PEAK=73490432 ELAPSED=3.972s EXIT=0

c1700-cont1117_live_reference_query_order_and_cold_recovery.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 18.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69906432 ELAPSED=18.687s EXIT=0

c1700-cont1118_live_lifecycle_query_lease.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 30.92s
PROCESS_GROUP_RSS_SAMPLED_PEAK=70893568 ELAPSED=30.972s EXIT=0

c1700-cont1231_aggregate_query_forest_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 1.82s
PROCESS_GROUP_RSS_SAMPLED_PEAK=97804288 ELAPSED=1.861s EXIT=0

c1700-cont1236_integrated.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 38.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=134864896 ELAPSED=38.609s EXIT=0

c1700-cont1242_unordered_tree_rolling_n4096.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 129.48s
PROCESS_GROUP_RSS_SAMPLED_PEAK=144306176 ELAPSED=129.529s EXIT=0

c1700-cont1251_building_exact_physical_revoke.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 308.54s
PROCESS_GROUP_RSS_SAMPLED_PEAK=354353152 ELAPSED=308.618s EXIT=0

c1700-cont1251_building_exact_single_flight_matrix.log
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
CONT1543_INDEPENDENT_OWNERS payload={0, 12} relink={12, 24, 25} union={0, 12, 24, 25}
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 12.32s
PROCESS_GROUP_RSS_SAMPLED_PEAK=84451328 ELAPSED=12.421s EXIT=0

c1700-cont1252_shared_preview_pressure_matrix.log
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 8.79s
PROCESS_GROUP_RSS_SAMPLED_PEAK=78659584 ELAPSED=8.844s EXIT=0

c1700-cont1267_pinned_retry_suffix_does_not_hold_writer_turn.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
CONT1621_NATIVE_ROSTER inherited=0 changed=1 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=1 roster=1
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 5.21s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80478208 ELAPSED=5.231s EXIT=0

c1700-cont1273_mixed_query_history_rolling.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 26.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80072704 ELAPSED=26.096s EXIT=0

c1700-cont1333_bootstrap_and_residual_classes_admit_overlap_once_runtime_wide.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.084s EXIT=0

c1700-cont1377_native_physical_cold_staging_same_wire_and_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1700-cont1389_typed_column_observed_transition_accounts_actual_native_layout.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7311360 ELAPSED=0.096s EXIT=0

c1700-cont1413_flat_native_owner_admits_before_copy_and_transfers_only_chunk_bytes.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1700-cont1465_retained_graph_catalog_shares_and_retires_original_backing.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.083s EXIT=0

c1700-cont1472_placement_window_exact_requested_layout_one_short.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.05s
PROCESS_GROUP_RSS_SAMPLED_PEAK=6139904 ELAPSED=0.096s EXIT=0

c1700-cont1496_hot_native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3485696 ELAPSED=0.094s EXIT=0

c1700-cont1507_bootstrap_physical_directory.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=23691264 ELAPSED=0.261s EXIT=0

c1700-cont1509_observe_old.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.49s
PROCESS_GROUP_RSS_SAMPLED_PEAK=61538304 ELAPSED=0.582s EXIT=0

c1700-cont1521_residual_target_keeps.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 5.60s
PROCESS_GROUP_RSS_SAMPLED_PEAK=68898816 ELAPSED=5.644s EXIT=0

c1700-cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births.log
test tests::cont1548_sparse_lineage_rechecks_changed_passthrough_and_native_births ... CONT1548_SPARSE_BIRTHS mode=0 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=1 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
CONT1548_SPARSE_BIRTHS mode=2 unchanged_leaves=39 shared_catalog_nodes=4 unrelated_B1_owners_same=true source_births_exact=true implicit_support_floor_rebind=true exact_native_descriptor_roster=true cold=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 4.85s
PROCESS_GROUP_RSS_SAMPLED_PEAK=69488640 ELAPSED=4.934s EXIT=0

c1700-cont1549_same_native_raw_and_dirty_wire_envelope_is_exact.log
test rnd_cont62_chunk_authority::cont1549_same_native_raw_and_dirty_wire_envelope_is_exact ... CONT1549_EXACT_RAW_DIRTY bytes=9832389 dirty=9832069 raw=320 one_short=true unchanged_source=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.69s
PROCESS_GROUP_RSS_SAMPLED_PEAK=28459008 ELAPSED=0.746s EXIT=0

c1700-cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire.log
test rnd_cont62_chunk_authority::cont1552_bitmap_rank_slab_matches_sparse_slot_map_and_native_wire ... CONT1552_BITMAP_SLAB operations=512 live_payload_owners=1 per_cell_outer_arc=0 native_wire=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3993600 ELAPSED=0.094s EXIT=0

c1700-cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire.log
test rnd_cont62_chunk_authority::cont1560_borrowed_fresh_reuses_no_retired_slot_and_matches_exact_wire ... CONT1560_BORROWED_FRESH same_wire=true exact_monotone_id=true retires_original=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.01s
PROCESS_GROUP_RSS_SAMPLED_PEAK=3600384 ELAPSED=0.105s EXIT=0

c1700-cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes.log
test rnd_cont62_chunk_authority::cont1565_exact_native_image_cache_keeps_original_owner_not_equal_new_bytes ... CONT1565_IMAGE_IDENTITY exact_owner=true independent_equal_not_same=true weak_admission_no_pin=true newer_cold_exact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=7012352 ELAPSED=0.087s EXIT=0

c1700-cont1574_initial_exact_equi_join_cold_and_b1_share_budget.log
test direct_relation_root::cont1106_private_placement_tests::cont1574_initial_exact_equi_join_cold_and_b1_share_budget ... CONT1574_EAGER_PHYSICAL_SCOPE source=400x400 output=2 archive_pinned=3336 fixed_arrays=3272 shared_fund=64 original_wire=true concurrent_pressure=true last_release=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.10s
PROCESS_GROUP_RSS_SAMPLED_PEAK=37449728 ELAPSED=0.171s EXIT=0

c1700-cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin.log
test tests::cont1583_extent_sync_offturn_serves_source_writer_before_exact_rejoin ... CONT1583_DETACHED_SYNC mode=0 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=1 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
CONT1583_DETACHED_SYNC mode=2 writer_served=true offturn_exact_rejoin=true cold_compact=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 7.80s
PROCESS_GROUP_RSS_SAMPLED_PEAK=74858496 ELAPSED=7.863s EXIT=0

c1700-cont1635_fused_native_birth_remove_relink_preserves_exact_chunk_owners.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.085s EXIT=0

c1700-cont1645_factorized_query_history_rolling_writers_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 15.73s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81125376 ELAPSED=15.762s EXIT=0

c1700-cont1654_pointwise_native_bootstrap_shares_exact_b1_physical_source_budget.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=282624 ELAPSED=0.085s EXIT=0

c1700-cont1668_factorized_query_history_closed_fence_matrix.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 16.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=81072128 ELAPSED=16.752s EXIT=0

c1700-cont1685_real_writers_queue_during_closed_fence_and_reform.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 29.75s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80994304 ELAPSED=29.813s EXIT=0

c1700-cont1696_archived_query_uses_exact_borrowed_fifo.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.087s EXIT=0

c1700-cont1697_nonrelation_proof_with_large_unaffected_state_and_real_fence.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 18.77s
PROCESS_GROUP_RSS_SAMPLED_PEAK=77565952 ELAPSED=18.861s EXIT=0

c1700-cont718_row_local_wal_retains_noninjective_raw_preimage_and_rejects_forgery.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 0.41s
PROCESS_GROUP_RSS_SAMPLED_PEAK=63565824 ELAPSED=0.499s EXIT=0

c1700-delta.log
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
CONT1601_PREPARE_SHARED_ROWLOCAL same_original_owner=true wrong_frontier_rejected=true PASS
CONT1579_PREPARE_SHARED_ROSTER no_second_table=true exact_owner_fields=true PASS
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 1.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=80424960 ELAPSED=1.131s EXIT=0

c1700-fence-profile.log
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
CONT1621_NATIVE_ROSTER inherited=0 changed=3 exact_reuse=false
CONT1546_SPARSE_LINEAGE checked=0 rewritten=3 roster=3
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 188 filtered out; finished in 26.16s
PROCESS_GROUP_RSS_SAMPLED_PEAK=83628032 ELAPSED=26.242s EXIT=0

c1700-final16.log
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 186 filtered out; finished in 14.02s
PROCESS_GROUP_RSS_SAMPLED_PEAK=138178560 ELAPSED=14.064s EXIT=0

c1700-historical.log
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 184 filtered out; finished in 35.67s
PROCESS_GROUP_RSS_SAMPLED_PEAK=131678208 ELAPSED=35.680s EXIT=0

c1700-native.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.06s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1715277824 ELAPSED=108.235s EXIT=0

c1700-semantic-pin.log
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 743 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=0 ELAPSED=0.082s EXIT=0

c1700-transport-doc.log
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=108523520 ELAPSED=0.163s EXIT=0

c1700-transport-matrix.log
test result: ok. 40 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
PROCESS_GROUP_RSS_SAMPLED_PEAK=1014554624 ELAPSED=49.558s EXIT=0

## CONT1296 exact production acceptance review
The reference is the original carried ZDM tracker, not the SQLite benchmark or a broader AST. No new mandatory query families were introduced.

### #14 integrated native acceptance (c1694)
- Native call chain: `commit_source_issued_finite655` / genuine guarded group → exact lease suffix and shared covered allocation owner → `prepare_source_native_migration_lineage_at1086` → `issue_verified_migration_images1086` → existing native ordered or admitted pointwise query → B1 and Physical → native PREPARE/COMMIT and independent cold replay. The explicitly scoped non-leased eager evaluator is not a rolling fallback, has a shared requested-layout owner with placement, and has not been declared covered for every recursive operator by bootstrap evidence.
- Original functions independently verify same-ID COW/old pinned owners, explicit touched B1 coordinates, selected fallback-independent bounded native queries, exact accepted/one-short windows, unchanged physical wire, original archive lifetime, revocation/reack, source writer result and final cold+compact. Exact three-profile physical revoke fixture remains 31 × 300 KiB, not a smaller replacement. Original compound large cases and cold replay were not substituted with lower-level tests.
- Native positive suites on c1694 include 36 original typed query/order/cold cases, 84 typed lifecycle cases, 18 mixed Q/I/H and 18+18 scoped factorized open and closed, original all three 31 × 300 KiB physical profiles, three large >2^64 compound fixtures, N4096 and 72 integrated original crash cases. These do not alone prove the remaining general source-shaped, aggregate concurrent resident/transient/output contract for every already-admitted cold callback. Distinguish the fixed hot requested-layout policy from the cold contract. No public #14 closure from one fit workload or by increasing the policy.
- Pure incremental optimizations and alternate evaluators are deferred. c1695 persistent floor segment directory is a separate forward option; bounded old c1694 chain remains the only source eligible for this stable track.

### #17 exact wait and service proof audit
- A hard cap proof reports model work separately from OS latency. Original 256 suffix records, 4096 mutations, 8 MiB suffix, 1,048,576 fanout, max 65,536 actual residual graph work, 4096 inspected fragments, 16 MiB inspected/native sealed total, 65,536 arena node records, 262,144 arena reads, 256 predecessor packs, 4,096 checked prerequisites; none is a duration. For c1694, an arena read traverses at most 257 immutable segments in the residual, binary-searching the local offset index; per-segment record count is bounded by the native pack/record length. No c1695 algorithm required to give this finite (conservative) term. Successful native API counts: k chunk writes + 9 control write_all, k≤256, four sync_data, one sync_all and one set_len. Encrypted nonce and actual filesystem service are explicit, not hidden in the API count.
- Known proof gap, not an observed timeout: closed `prepare_source_native_migration_lineage_at1086` currently compares `ModelNonRelationState` twice, before and after the mixed-suffix classification. Its CowMap and ModelFields compare hooks can traverse different retained owners, including unaffected model coordinates if shared backing shortcuts do not apply. This cost cannot be claimed charged to the 4096 mutations without an authority/geometry proof or an independently measured exact fix. A single legal semantic mutation can change the CowMap owner; the read has no explicit suffix-based ceiling. This must not be hidden by timing simple factorized fixtures. Existing small guarded mixed suites are behavior evidence but are not an adversarial whole-model proof.
- Final #16 full matrix is a regression after final actual #14/#17 decisions, even though its exact earlier 72-case run is already green on this source.

### Forward exact acceptance fixes (not promoted in CONT1296)
Cold has two independent checks: the shared `certify_cold_retained_relation_from_pin1435` (called by production retained history as well as a diagnostic wrapper; the wrapper alone is cfg(test)) and descriptor `replay_schema_migration1106` → `transport_revision_with_query_placement1106`. The latter cloned an independently evaluated result via `rows().to_vec()` and later allocated another complete array via `materialize_owned()` before issuing the already-verified B1 placements. c1699 consumes the independently evaluated row array, transfers unique rewritten rows into newly issued Carriers, and keeps independent wire/order/raw checks. The RowLocal source is borrowed without duplicating the input. The source-owned outer/inner-pointer preservation gets a separate exact unit. For the shared retained-source verifier, c1699 compares three independent streams including their termination, preserving wrong-row, wrong-order and missing-item rejection. The c1696/c1697/c1698 intermediate checks exposed a test-only-wrapper versus shared-runtime helper attribute error (EXIT 101, not a runtime failure); c1699 restores the precise boundary and uses the existing native borrowed raw matcher.
For #17 c1699 removes full extensional equality only from fenced production branches: identical immutable carrier/field/lifecycle roots are the unchanged proof, and a real mixed source requires the same admitted forward/reverse guards and exact prior Identity ownership (or the existing verified field derivative). Unknown provenance is not assumed equal. The actual 1 vs 4096 unchanged non-relation model fixture queues a real writer during the fence, checks every unchanged owner on old/live/cold sides, preserves first writer's guard, and reforms the queued writer after publication. This test and the unchanged original heavy/hash/fault matrices do not count for c1699 until complete checks on its exact executable.

## CONT1297 exact relevant edits, test promotion only when green

- c1699 keeps semantic evaluation independent of durable native bytes. The authenticated handle placement does not supply Query values. In retained history certify every exact raw source row and B1 occurrence from three borrowed streams and a common end marker. Before the cut this helper allocated one source row-array, one expected FIFO and one observed FIFO. It is called by the production retained authority and by a diagnostic wrapper. The diagnostic remains independent of the actual graph/candidate and can reject unequal raw bits, unequal handles and extra/truncated streams.
- Independently evaluated Query results are moved from owned enum into the private target relation, then into fresh B1 Carriers with the exact original placed handles. Model storage transfers uniquely owned outer/inner backing; encountering a shared or existing persistent root fails rather than silently rematerializing. These results are produced only by rewrite execution, not Passthrough. The pinned original RowLocal slice is borrowed, not cloned. Caps and format unchanged. This scopes the previously duplicated source-shaped cold path; it does not assert that every allocator request on arbitrary historical schemas is one universal constant.
- Closed status authorizes only exact immutable carrier, field and lifecycle owners for the unchanged branch; no independent equal map is accepted as issuer. A different owner enters mixed derivation only with the preexisting recognized field derivative or exact certified Identity seed plus real ascending WAL chain through `semantic_delta_from_prior1089` and both admitted guard directions. It does not substitute equal IDs for contents or weaken mixed validation. The non-fenced path retains extensional equality (once) where previously used. Actual 1/4096 fixture is the old guarded group and writer-reformation path, scaled solely in unaffected semantic state; test callback time is not a bound.
- The actual initial c1698 lower command had all executable unit/integration suites green (model 39+1 inherited ignored, persistent 88, query 473+21 inherited ignored, transport 40, several integration cases); the aggregate cargo command exited 1 because rustdoc could not resolve kernel_identity, kernel_persistent and kernel_lifecycle. This is not a green integrated command. Exact separate retry is required before promotion; compare the four relevant crate trees byte-for-byte before reusing only those specific test binaries.

Exact c1699 separate doc retry resolved the lower harness incident without a code or policy workaround: all four zero-doctest rustdoc stages exited 0 (bounded command 105.919s). Aggregate earlier exit 1 stays in the ledger. Separate exact runtime unit/integration acceptance is required and reported individually.

For c1700 the archival logical evaluator now reads the same independent semantic source through the original native checked evaluation mode. Only the authenticated existing placement length can be a root count hint; the computed results still have to match that length, their raw contents are never supplied by the durable image. Unknown placement does not install a false zero count. No new query router, variants, file format or fixed cold cap. Whole-snapshot type check exit 0 (92.419s; group sampled peak 3,112,931,328 B); exact changed transport unit/integration and docs exit 0; exact lower WAL/causal/delta/capsule/semantic-pin filters exit 0. Complete native matrix and final #16 remain separate gates for any selected closure.

Exact c1699 standalone fully verified predecessor is green (50 validated scopes), including both original heavy matrices, 6 genuine scale probes and original complete typed/cold/fault proofs. The c1700 change is not attributed to c1699 or to evergreen inherited results. Old segment floor directory is deferred and not promoted despite isolated positive proof.

Exact c1700 ordinary forced-fence profile without the synchronizing queue hook: 18/18 EXIT 0 (26.242s for its test process), maximum observed closed interval 230.741 ms, lease maximum holder 218.063 ms, explicit fenced stage+publish sample maximum 218.102 ms, initial/reservation telemetry is reported as scope-specific. This ran alongside independent native regression cases on the same host; it is a sample, not a paired benchmark or an upper bound. The separately synchronized actual FIFO test also exits 0: 18/18 cohorts and 126 stale old-epoch calls followed by 126 reformed commits, exact cold durable prefixes. Six real 1/4096 untouched-owner cohorts have a separate exact status (EXIT 0, 18.861s process elapsed).

### Gate proof outline to accompany the exact selected source

**#14, typed and affected dependency contract.** The accepted domain is the original verified native migration grammar with ordered occurrence authority or certified occurrence-local pointwise projection. This is not arbitrary SQL or all unsupported AST shapes. For genuine moving HEAD, absence of the exact prior root, lease suffix or ordered graph is a refusal, never permission to rebuild an unrelated model under closed authority. Distinct hot caps are checked source-aware: activation capture uses the original pinned relation counts and verified dependency fanout, a single private bootstrap and a shared CoveredPreviewBudget1252; signed preview consumes exact affected work/bytes before ACK. Forest roots share the ledger/owner rather than restating credit. Retained Native/Global tuple/order/map/locator/Physical/limb owners keep the issuing fund until the last pin; one-short/rollback and exact independently counted source owners are required on the same candidate. Existing finite graph specializations retain original logical/FIFO semantics across output multiplicities >2^64. A covered scratch limit is not a bound on allocator RSS.

**Cold distinction.** The source row array and B1 occurrence stream are authentic and bounded by stored native shape, not by an input caller-provided expected count. Independently reconstructed logical and Physical sources and target Query results retain original raw values/order and reject count/identity mismatch. Checked source-shaped reserves and a docked root cardinality constrain layout; there is deliberately no assertion that a large durably accepted cold replay must fit the incremental hot scratch cap. The exact archived source witness now has constant extra iterator authority (no retained copies of rows/handles); already checked evaluated row arrays move instead of being copied twice. For simultaneously retained logical outputs, the shallow allocated row roster is additive across roots; evaluator temporary scratch is sequential, not multiplied by their number. Old source storage and receipt frames are separately pinned; actual allocator overhead, RSS and I/O must not be conflated.

**#17, admission and bounded FIFO service.** Let q be earlier ordinary ordinals at ticket registration, with exactly one migration already active or earlier. The native lane lock controls waiting, yield_to_writer, active and the head together. Release of an open migration turn with queued tickets sets yield_to_writer. While this flag is set, another open migration turn cannot enter before a head ordinary writer advances the queue. At most q+1 open migration holds can interpose after any existing in-flight residual; the one fenced residual is a separate term. The durable old-epoch queued request may be returned stale after a schema cut, and a fresh exact endpoint reformation succeeds; this is not false “every old request commits.” A bound for the ticket is residual_in_flight + (q+1) H_open + q W_ordinary + F_closed under explicitly bounded OS scheduler, allocation and device service. Earlier additional migration ordinals add their own closed terms; younger ordinals cannot overtake. Closed abort/rejection releases native authority and does not create an alternate publisher. No unconditional millisecond claim.

The bounded closed residual's work envelope is not a duration: graph Work ≤65,536, suffix ≤256 records / 4096 coordinates / 8 MiB /1,048,576 fanout, semantic registry and full target validation are not rebuilt after closure, and old nonrelation equality is now three constant-size owner comparisons (plus prior pinned Identity proof for mixed) rather than comparison of old model payloads. Genuine mixed/field changes consume their original signed forward/reverse WAL certificate, validation and affected native derivative. c1699 real scale changes 1→4096 unaffected model owners, but both keep the exact one-extent I/O envelope in each profile. Published native mini-journal is also capped: ≤4096 fragments /16 MiB inspected, stored native pack ≤16 MiB including encryption overhead, ≤65,536 node records and 262,144 reads, ≤256 predecessor packs, ≤4096 prerequisites, chunk size 64 KiB. Each native arena read sees at most 257 segments under original caps; their ordered offsets admit binary lookup. Successful fenced residual's extent has k≤256 calls plus exactly 9 control write_all, four sync_data, one sync_all and one set_len. API call counts are not raw syscalls or disk/fsync service. Existing checksum/AEAD charging is by serialized payload, not a pure constant unrelated to the cap.


## Exact original gate verdict and final recertification
#14: the original covered native Query rewrite through exact source counts and forest/physical owner admission, original 31 x 300 KiB/revoke/restart, N4096, typed live-reference/lifecycle, wide compound and independent cold replay are green. The accepted domain is the original covered native shape, not an unrestricted new query grammar and not a whole-heap 16 MiB claim. Both cold copy sites were removed. Typed FIFO wire/raw results are independently recomputed; logical archived Query now uses the existing checked source-sized evaluator with exact authenticated placement cardinality only. #17: native FIFO fairness proof under bounded OS/device service plus bounded durable residual work/bytes/API calls; exact old nonrelation compare removed from the fenced branch, same immutable owner or same original guarded/derived suffix. Three profiles x two scales (1/4096 untouched nonrelation owners), 18 actual 1/4/16-writer queued cohorts and same exact durable prefixes under original caps. No synchronous fsync wall-clock SLA, no cgroup claim. Final #16 is recertified separately only after this decision; the previously green 72 cases are not reused as that final run.

- #14/#17 gate decision UTC: 2026-12-03T16:40:19.358190+00:00
- #16 started UTC: 2026-12-03T16:40:19.359055+00:00
- #16 immutable native executable SHA256: 7ab8d9d5471c005f5da68eb1449ab456f123de1c0f3d8fb6f7f93f900634d164
- #16 exact independent rerun: 72/72 original cases, PROCESS_GROUP_RSS_SAMPLED_PEAK=138178560 ELAPSED=14.064s EXIT=0.

## Files changed from exact CONT1296
- crates/kernel-model/src/storage.rs
- crates/kernel-plan/src/runtime_impl/durable/rowless_runtime371.rs
- crates/kernel-plan/src/runtime_impl/durable/runtime_open.rs
- crates/kernel-plan/src/test_parts/cont1168_relation_group.rs
- crates/kernel-transport/src/typed.rs
